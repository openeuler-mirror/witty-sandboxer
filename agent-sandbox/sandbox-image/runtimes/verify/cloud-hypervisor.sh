#!/bin/bash
###############################################################################
# verify/cloud-hypervisor.sh
# 检查 Cloud Hypervisor 安装与 KVM 可用性（只读，不修改系统）
#
# 使用：sudo bash verify/cloud-hypervisor.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "Cloud Hypervisor"
if [ -x /usr/local/bin/cloud-hypervisor ]; then
  report_ok "/usr/local/bin/cloud-hypervisor"
  /usr/local/bin/cloud-hypervisor --version || true
else
  report_miss "cloud-hypervisor；可执行 install/cloud-hypervisor.sh 安装"
fi

log "KVM"
check_kvm

log "调用方"
info "Conch / CubeSandbox / Kata（kata-clh）均可使用该二进制"
