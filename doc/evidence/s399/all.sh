#!/bin/bash
# 采集前须设 OMIT="getUserMedia audio|getDisplayMedia|document.domain 写|top.location 写"：前两项的授权弹窗会卡住无人值守的 Chrome，后两项会让 Moli 崩溃或丢失顶层页面，修好后可去掉。
cd "$(dirname "$0")"
# all.sh <chrome|moli> <目标> <前缀>：分组并行跑完全部组合
e=$1 t=$2 p=$3
g=("same|cross|cross allow 全部|cross allow *|cross allow 指定源|same allow none" "same allowfullscreen|cross allowfullscreen|cross allowpaymentrequest|srcdoc|srcdoc allow none|about:blank|data|blob" "sandbox scripts|sandbox scripts same-origin|sandbox 全开|sandbox scripts allow geo|sandbox srcdoc|csp sandbox 头" "header 禁用|header 给自己|旧 Feature-Policy|TT 头|TT 名单头|TT meta" "TT 仅名单|TT none|TT 仅报告|csp 属性|csp 属性 子页未同意|credentialless")
r(){ i=$1; ONLY="$2" TOP="$3" timeout 100 node run.cjs $e $t $p-$i.json 2>&1 | grep -v WARNING; }
if [ "$4" = a ]; then ( r 0 "${g[0]}" plain; r 1 "${g[1]}" plain ) & ( r 2 "${g[2]}" plain; r 3 "${g[3]}" plain; r 4 "${g[4]}" plain ) & wait
else ( r 5 "" "top 禁用权限"; r 6 "" "top 允许跨源" ) & ( r 7 "" "top TT"; r 8 "" "top TT meta"; r 9 "" "top TT 名单" ) & wait; fi
