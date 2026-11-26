#!/bin/bash
###############################################################################
# verify/firecracker.sh
# 检查 Firecracker 安装与 KVM 可用性（只读，不修改系统）
#
# 使用：sudo bash verify/firecracker.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "Firecracker"
if [ -x /usr/local/bin/firecracker ]; then
  report_ok "/usr/local/bin/firecracker"
  /usr/local/bin/firecracker --version || true
else
  report_miss "firecracker；可执行 install/firecracker.sh 安装"
fi

if [ -x /usr/local/bin/jailer ]; then
  report_ok "/usr/local/bin/jailer"
else
  report_miss "jailer（可选，用于生产 jail 模式）"
fi

log "KVM"
check_kvm

log "Kubernetes RuntimeClass"
info "Firecracker 通过 Kata 的 kata-fc RuntimeClass 使用（仅 Kubernetes）"
