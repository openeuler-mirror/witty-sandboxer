#!/bin/bash
###############################################################################
# verify/conch.sh
# 检查 Conch（conchd）安装与运行条件（只读，不修改系统）
#
# 使用：sudo bash verify/conch.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "Conch 服务"
if systemctl list-unit-files conchd.service 2>/dev/null | grep -q '^conchd\.service'; then
  report_ok "conchd.service 已安装"
  systemctl is-active --quiet conchd && report_ok "conchd 运行中" || report_miss "conchd 未运行"
else
  report_miss "conchd；可执行 install/conch.sh 安装"
fi

log "Cloud Hypervisor（Conch 定制版）"
if [ -x /usr/local/bin/cloud-hypervisor ]; then
  report_ok "/usr/local/bin/cloud-hypervisor"
else
  report_miss "cloud-hypervisor"
fi

log "主机依赖"
[ -x /usr/libexec/cni/bridge ] && report_ok "CNI bridge" || report_miss "CNI bridge"
[ -x /usr/libexec/cni/host-local ] && report_ok "CNI host-local" || report_miss "CNI host-local"
grep -qw erofs /proc/filesystems && report_ok "EROFS 已加载" || report_miss "EROFS 未加载"
mkfs.erofs --help 2>&1 | grep -q -- --fsalignblks \
  && report_ok "mkfs.erofs 支持 --fsalignblks" \
  || report_miss "mkfs.erofs 不支持 --fsalignblks"
ip -4 route show default | grep -q '^default' \
  && report_ok "存在 IPv4 默认路由" \
  || report_miss "缺少 IPv4 默认路由（conchd 网络池会初始化失败）"

log "KVM"
check_kvm
