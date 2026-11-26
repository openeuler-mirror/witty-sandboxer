#!/bin/bash
###############################################################################
# smoke/conch.sh
# Conch 冒烟：校验 conchd 运行状态与所依赖的 VMM / 主机能力
#
# 使用：sudo bash smoke/conch.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
check_kvm

systemctl list-unit-files conchd.service 2>/dev/null | grep -q '^conchd\.service' \
  || die "未安装 conchd，请先执行 install/conch.sh"

log "conchd 状态"
systemctl is-active --quiet conchd || die "conchd 未运行：systemctl status conchd"

log "Cloud Hypervisor 版本"
/usr/local/bin/cloud-hypervisor --version

log "Conch 冒烟测试通过"
info "创建实际沙箱请使用 Conch CLI / Python SDK"
