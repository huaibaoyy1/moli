"""运行单进程池负载，测 Windows 进程内存及 CPU。仓库根目录运行。"""

import argparse
import ctypes as c
from ctypes import wintypes as w
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import threading
import time


class Counters(c.Structure):
    """对应 Windows PROCESS_MEMORY_COUNTERS_EX，进程打开失败时由调用者报告。"""

    _fields_ = [('cb', w.DWORD), ('faults', w.DWORD), *[(name, c.c_size_t) for name in (
        'peak_ws', 'ws', 'peak_paged', 'paged', 'peak_nonpaged', 'nonpaged', 'pagefile', 'peak_commit', 'private')]]


kernel = c.WinDLL('kernel32', use_last_error=True)
kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
kernel.OpenProcess.restype = w.HANDLE
kernel.CloseHandle.argtypes = [w.HANDLE]
file_time = c.POINTER(w.FILETIME)
kernel.GetProcessTimes.argtypes = [w.HANDLE, file_time, file_time, file_time, file_time]
kernel.GetSystemTimes.argtypes = [file_time, file_time, file_time]
kernel.GetProcessAffinityMask.argtypes = [w.HANDLE, c.POINTER(c.c_size_t), c.POINTER(c.c_size_t)]
kernel.SetProcessAffinityMask.argtypes = [w.HANDLE, c.c_size_t]
psapi = c.WinDLL('psapi', use_last_error=True)
psapi.GetProcessMemoryInfo.argtypes = [w.HANDLE, c.POINTER(Counters), w.DWORD]
psapi.GetProcessMemoryInfo.restype = w.BOOL


def latency(rows, field):
    """计算指定阶段的中位数及 P95。reset 缺少分段字段时返回 None。"""
    values = sorted(row[field] for row in rows if field in row)
    if not values:
        return None
    return {'p50Ms': round(statistics.median(values), 3), 'p95Ms': round(values[(95 * len(values) + 99) // 100 - 1], 3)}


def ticks(value):
    """读取 FILETIME 的 100 ns 计数，参数为 Win32 时间结构。"""
    return (value.dwHighDateTime << 32) + value.dwLowDateTime


def cpu_stats(samples, logical):
    """用连续进程和系统时间差计算整机百分比及 200 ms 滑窗峰值。"""
    def utilization(begin, end):
        """返回区间的进程及整机百分比，两个样本须按时间排列。"""
        wall = end[4] - begin[4]
        process = (end[5] - begin[5]) * 10000 / (wall * logical)
        machine = (end[6] - begin[6]) * 100 / (end[7] - begin[7])
        return process, machine

    if len(samples) < 2 or samples[0][7] == samples[-1][7]:
        return None
    average, system_average = utilization(samples[0], samples[-1])
    peaks = []
    left = 0
    for right, end in enumerate(samples):
        if end[4] - samples[left][4] < 200_000_000:
            continue
        while end[4] - samples[left + 1][4] >= 200_000_000:
            left += 1
        peaks.append(utilization(samples[left], end))
    return {'processAvgPct': round(average, 2), 'systemAvgPct': round(system_average, 2),
            'processPeak200msPct': round(max(row[0] for row in peaks), 2) if peaks else None,
            'systemPeak200msPct': round(max(row[1] for row in peaks), 2) if peaks else None,
            'sampleCount': len(samples)}


def run(artifact, mode, slots, rounds, workload, cpu_count):
    """测一次指定 DLL 和池配置。超时清理由本次子进程承担，错误输出含阶段。"""
    command = ['node', 'scripts/bench-embed-pool.cjs', str(artifact), mode, str(slots), str(rounds), workload]
    proc = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding='utf-8',
                            creationflags=subprocess.CREATE_NO_WINDOW, env={**os.environ, 'NO_PROXY': '127.0.0.1,localhost'})
    handle = kernel.OpenProcess(0x1400 | (0x0200 if cpu_count else 0), False, proc.pid)
    if not handle:
        proc.kill()
        proc.communicate()
        raise c.WinError(c.get_last_error())
    mask, system_mask = c.c_size_t(), c.c_size_t()
    try:
        if not kernel.GetProcessAffinityMask(handle, c.byref(mask), c.byref(system_mask)):
            raise c.WinError(c.get_last_error())
        if cpu_count and cpu_count < mask.value.bit_count():
            allowed = [index for index in range(mask.value.bit_length()) if mask.value & (1 << index)]
            mask.value = sum(1 << index for index in allowed[:cpu_count])
            if not kernel.SetProcessAffinityMask(handle, mask.value):
                raise c.WinError(c.get_last_error())
    except Exception:
        proc.kill()
        proc.communicate()
        kernel.CloseHandle(handle)
        raise
    samples = []
    stop = threading.Event()

    def poll():
        """外部采样，子进程退出后停止。无参数、无返回值。"""
        counter = Counters(cb=c.sizeof(Counters))
        creation, exited, pk, pu, idle, sk, su = [w.FILETIME() for _ in range(7)]
        while not stop.is_set() and psapi.GetProcessMemoryInfo(handle, c.byref(counter), counter.cb):
            if not kernel.GetProcessTimes(handle, c.byref(creation), c.byref(exited), c.byref(pk), c.byref(pu)):
                break
            if not kernel.GetSystemTimes(c.byref(idle), c.byref(sk), c.byref(su)):
                break
            total = ticks(sk) + ticks(su)
            samples.append((time.time_ns() / 1e6, counter.private, counter.peak_commit, counter.peak_ws, time.perf_counter_ns(),
                            ticks(pk) + ticks(pu), total - ticks(idle), total))
            stop.wait(.008)

    sampler = threading.Thread(target=poll)
    sampler.start()
    try:
        stdout, stderr = proc.communicate(timeout=150)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.communicate()
        raise
    finally:
        stop.set()
        sampler.join()
        kernel.CloseHandle(handle)
    if proc.returncode:
        raise RuntimeError(f'{command}: exit {proc.returncode}\n{stderr}\n{stdout[-2000:]}')
    marks = {mark['label']: mark for line in stdout.splitlines() if line.startswith('{') for mark in [json.loads(line)]}
    end = marks['measure-end']
    mib = 1024 ** 2
    after = [row[1] / mib for row in samples if marks['after-pages']['at'] <= row[0] < marks['after-browsers']['at']]
    live = [row[1] / mib for row in samples if marks['simultaneously-loaded']['at'] <= row[0] < marks['simultaneously-loaded']['at'] + 140]
    measured = [row for row in samples if marks['measure-start']['at'] <= row[0] <= end['at']]
    assert len(end['rows']) == slots * rounds and end['maxActive'] == slots, (mode, slots, end['maxActive'])
    assert after and live, (mode, slots, len(after), len(live), len(samples))
    return {'mode': mode, 'slots': slots, 'jobs': len(end['rows']), 'maxActive': end['maxActive'], 'poolStartupMs': round(marks['browser-pool']['ms'], 3),
            'initialPagesMs': round(marks['initial-pages']['ms'], 3), 'wallMs': round(end['wallMs'], 3), 'cpuMs': round(end['cpuMs'], 3),
            'logicalProcessors': os.cpu_count(), 'affinityLogicalProcessors': mask.value.bit_count(), 'affinityMask': hex(mask.value),
            'cpu': cpu_stats(measured, os.cpu_count()),
            'jobsPerSecond': round(1000 * len(end['rows']) / end['wallMs'], 1), 'cycle': latency(end['rows'], 'cycleMs'),
            'recycle': latency(end['rows'], 'recycleMs'), 'newPage': latency(end['rows'], 'createMs'), 'close': latency(end['rows'], 'closeMs'),
            'peakCommitMiB': round(max(row[2] for row in samples) / mib, 2), 'peakWorkingSetMiB': round(max(row[3] for row in samples) / mib, 2),
            'livePrivateMiB': round(statistics.median(live), 2), 'afterPagesPrivateMiB': round(statistics.median(after), 2), 'sampleCount': len(samples)}


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('dll', type=Path)
parser.add_argument('--slots', type=int, nargs='+', default=[1, 4, 8, 16, 32])
parser.add_argument('--rounds', type=int, default=15)
parser.add_argument('--repeats', type=int, default=2)
parser.add_argument('--modes', choices=['rebuild', 'reset'], nargs='+', default=['rebuild', 'reset'])
parser.add_argument('--cpu-count', type=int)
parser.add_argument('--workload', choices=['loaded', 'blank'], default='loaded')
parser.add_argument('--output', type=Path)
args = parser.parse_args()
assert args.cpu_count is None or args.cpu_count > 0
artifact = args.dll.resolve(strict=True)
runs = []
for repeat in range(args.repeats):
    for slots in args.slots:
        for mode in (args.modes if repeat % 2 == 0 else args.modes[::-1]):
            row = run(artifact, mode, slots, args.rounds, args.workload, args.cpu_count)
            runs.append(row)
            print(json.dumps(row), flush=True)
if args.output:
    with args.output.open('x', encoding='utf-8') as output:
        json.dump({'artifact': str(artifact), 'sha256': hashlib.sha256(artifact.read_bytes()).hexdigest(),
                   'workload': args.workload, 'roundsPerSlot': args.rounds, 'repeats': args.repeats, 'runs': runs}, output, indent=2)
