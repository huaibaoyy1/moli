//! 从旧Huaibao/lib.rs迁入的候选字节与SHA压缩核心；调用者先验证整数范围，热循环复用缓冲。
use sha2::{compress256, digest::{generic_array::GenericArray, typenum::U64}};
use crate::SearchParams;

pub(crate) struct Candidate { temp: Vec<u8>, width: Vec<u8>, level: usize, offset: i64, mask: i64, shift: u32 }
impl Candidate {
    /// 预计算候选固定参数；params须已通过prepare，返回独立字节状态，无错误，不访问Page。
    pub(crate) fn new(params: &SearchParams) -> Self { Self { temp: params.temp.as_bytes().to_vec(), width: params.hex_width.as_bytes().to_vec(), level: params.first1 as usize, offset: params.first2, mask: params.ends, shift: params.first1 as u32 * 4 } }
    /// 每个区间取得一次候选缓冲；无参数，返回含固定前缀的Vec，无业务错误，后续循环复用。
    pub(crate) fn buffer(&self) -> Vec<u8> { let mut buffer=self.temp.clone();buffer.reserve(32);buffer }
    /// 写入旧版候选；z须在已校验的非负区间内，buffer为本块独占缓冲，返回长度，无外部调用；溢出已在prepare前置拒绝。
    pub(crate) fn write(&self, z: i64, buffer: &mut Vec<u8>) -> usize {
        buffer.truncate(self.temp.len());
        append_hex(buffer, self.offset + (z >> self.shift));
        let masked=z & self.mask;let len=hex_length(masked);
        if self.level>len { let take=(self.level-len).min(self.width.len());buffer.extend_from_slice(&self.width[self.width.len()-take..]); }
        append_hex(buffer,masked);buffer.len()
    }
}

/// 计算非负整数十六进制长度；value已校验，返回位数，无错误和分配。
fn hex_length(value: i64) -> usize {
    if value == 0 {
        return 1;
    }
    let mut bits = 0usize;
    let mut current = value;
    while current > 0 {
        bits += 1;
        current >>= 1;
    }
    (bits + 3) >> 2
}

/// 将非负value写入buffer；无返回或业务错误，沿用旧版小整数快路径及固定栈缓冲，禁止输入负数。
fn append_hex(buffer: &mut Vec<u8>, value: i64) {
    const LOOKUP: &[u8; 16] = b"0123456789abcdef";
    let value = value as u64;
    if value < 0x10 {
        buffer.push(LOOKUP[value as usize]);
        return;
    }
    if value < 0x100 {
        buffer.push(LOOKUP[(value >> 4) as usize]);
        buffer.push(LOOKUP[(value & 0xf) as usize]);
        return;
    }
    if value < 0x1000 {
        buffer.push(LOOKUP[(value >> 8) as usize]);
        buffer.push(LOOKUP[((value >> 4) & 0xf) as usize]);
        buffer.push(LOOKUP[(value & 0xf) as usize]);
        return;
    }
    if value < 0x10000 {
        buffer.push(LOOKUP[(value >> 12) as usize]);
        buffer.push(LOOKUP[((value >> 8) & 0xf) as usize]);
        buffer.push(LOOKUP[((value >> 4) & 0xf) as usize]);
        buffer.push(LOOKUP[(value & 0xf) as usize]);
        return;
    }
    if value < 0x100000 {
        buffer.push(LOOKUP[(value >> 16) as usize]);
        buffer.push(LOOKUP[((value >> 12) & 0xf) as usize]);
        buffer.push(LOOKUP[((value >> 8) & 0xf) as usize]);
        buffer.push(LOOKUP[((value >> 4) & 0xf) as usize]);
        buffer.push(LOOKUP[(value & 0xf) as usize]);
        return;
    }
    let width = hex_length(value as i64);
    let mut digits = [0u8; 16];
    let mut current = value;
    for index in (0..width).rev() {
        digits[index] = LOOKUP[(current & 0xf) as usize];
        current >>= 4;
    }
    buffer.extend_from_slice(&digits[..width]);
}

/// 按旧版填充SHA数据块；candidate为UTF-8候选字节，blocks须零初始化且容量足够，无返回和业务错误，写入标准大端bit长度。
fn fill_padded_blocks(candidate: &[u8], blocks: &mut [GenericArray<u8, U64>]) {
    for (index, chunk) in candidate.chunks(64).enumerate() {
        blocks[index][..chunk.len()].copy_from_slice(chunk);
    }
    let pad_block = candidate.len() / 64;
    let pad_offset = candidate.len() % 64;
    blocks[pad_block][pad_offset] = 0x80;
    let bit_length = (candidate.len() as u64) * 8;
    let last = blocks.len() - 1;
    blocks[last][56..64].copy_from_slice(&bit_length.to_be_bytes());
}

/// 执行旧版SHA256压缩；candidate为完整候选字节，返回八个最终状态字，无业务错误；短输入使用栈块，长输入分配块数组。
pub(crate) fn hash_candidate(candidate: &[u8]) -> [u32; 8] {
    const INITIAL_STATE: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let block_count = (candidate.len() + 9 + 63) / 64;
    if block_count <= 2 {
        let mut blocks = [GenericArray::<u8, U64>::default(); 2];
        fill_padded_blocks(candidate, &mut blocks[..block_count]);
        let mut state = INITIAL_STATE;
        compress256(&mut state, &blocks[..block_count]);
        state
    } else {
        let mut blocks = vec![GenericArray::<u8, U64>::default(); block_count];
        fill_padded_blocks(candidate, &mut blocks);
        let mut state = INITIAL_STATE;
        compress256(&mut state, &blocks);
        state
    }
}

/// 将目标摘要转为八状态字；digest为解码后的32字节，返回大端u32数组，无错误，只在任务准备时调用。
pub(crate) fn digest_to_state(digest: &[u8; 32]) -> [u32; 8] {
    let mut state = [0u32; 8];
    for (index, word) in state.iter_mut().enumerate() {
        *word = u32::from_be_bytes([
            digest[index * 4],
            digest[index * 4 + 1],
            digest[index * 4 + 2],
            digest[index * 4 + 3],
        ]);
    }
    state
}

