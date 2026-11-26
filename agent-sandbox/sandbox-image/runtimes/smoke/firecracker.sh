#!/bin/bash
###############################################################################
# smoke/firecracker.sh
# Firecracker 冒烟：校验二进制与 KVM；Firecracker 只能通过 Kata 的
# kata-fc RuntimeClass 启动，若本机有 kubectl 则尝试起一个 Pod。
#
# 使用：sudo bash smoke/firecracker.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
check_kvm

[ -x /usr/local/bin/firecracker ] || die "未找到 firecracker，请先执行 install/firecracker.sh"
log "Firecracker 版本"
/usr/local/bin/firecracker --version

if ! has_cmd kubectl; then
  info "未安装 kubectl，跳过集群冒烟；可在 Kubernetes 节点上创建 RuntimeClass kata-fc 后验证"
  exit 0
fi

log "在集群中用 RuntimeClass kata-fc 启动 Pod"
kubectl run fc-smoke \
  --image=busybox --restart=Never \
  --overrides='{"spec":{"runtimeClassName":"kata-fc"}}' \
  -- uname -r
info "查看结果：kubectl logs fc-smoke；清理：kubectl delete pod fc-smoke"
