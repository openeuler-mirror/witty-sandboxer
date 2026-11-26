#!/bin/bash
###############################################################################
# smoke/cloud-hypervisor.sh
# Cloud Hypervisor 冒烟：校验二进制、KVM 可访问性
#
# Cloud Hypervisor 不是容器 runtime，冒烟只验证其可执行且能打开 /dev/kvm。
#
# 使用：sudo bash smoke/cloud-hypervisor.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
check_kvm

[ -x /usr/local/bin/cloud-hypervisor ] || die "未找到 cloud-hypervisor，请先执行 install/cloud-hypervisor.sh"

log "Cloud Hypervisor 版本"
/usr/local/bin/cloud-hypervisor --version

log "KVM 可访问性"
if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  info "/dev/kvm 可读写"
else
  die "/dev/kvm 不可读写，Cloud Hypervisor 无法启动虚拟机"
fi

log "Cloud Hypervisor 冒烟测试通过"
