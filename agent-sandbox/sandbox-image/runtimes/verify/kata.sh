#!/bin/bash
###############################################################################
# verify/kata.sh
# 检查 Kata Containers 安装与 Docker 注册状态（只读，不修改系统）
#
# 使用：sudo bash verify/kata.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "Kata Containers"
if [ -x /opt/kata/runtime-rs/bin/containerd-shim-kata-v2 ]; then
  report_ok "/opt/kata/runtime-rs/bin/containerd-shim-kata-v2"
elif has_cmd kata-runtime; then
  report_ok "kata-runtime（发行版包）"
else
  report_miss "Kata runtime；可执行 install/kata.sh 安装"
fi

log "KVM"
check_kvm

log "Docker runtime 'kata-runtime'"
if has_cmd docker && systemctl is-active --quiet docker; then
  if docker info --format '{{json .Runtimes}}' 2>/dev/null | grep -q '"kata-runtime"'; then
    report_ok "docker 已注册 kata-runtime"
  else
    report_miss "docker 未注册 kata-runtime"
  fi
else
  report_miss "docker 未运行"
fi
