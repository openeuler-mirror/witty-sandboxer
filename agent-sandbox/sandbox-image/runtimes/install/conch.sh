#!/bin/bash
###############################################################################
# install/conch.sh
# 安装 Conch 沙箱服务（conchd）及其运行依赖
#
# Conch 是基于 Cloud Hypervisor 的沙箱服务，通过 CLI / Python SDK 创建沙箱，
# 不是 Docker OCI runtime。conchd 需要 Conch 定制版 Cloud Hypervisor
# （v52.0-conch）以及 CNI / erofs / vsock 等主机能力。
#
# 使用：sudo bash install/conch.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/net.sh
source "${SCRIPT_DIR}/../lib/net.sh"

require_root
check_kvm

arch="$(detect_arch)"
install_pkgs curl tar iptables util-linux kmod erofs-utils

tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

# CNI 插件：优先使用发行版包，缺失时从官方 release 安装
if ! install_pkgs containernetworking-plugins 2>/dev/null; then
  warn "发行版未提供 containernetworking-plugins，改用官方 release"
  cni_version="$(github_latest_version containernetworking/plugins)" \
    || die "无法查询 CNI plugins 版本"
  cni_tgz="cni-plugins-linux-${arch}-v${cni_version}.tgz"
  download "https://github.com/containernetworking/plugins/releases/download/v${cni_version}/${cni_tgz}" \
    "${tmpdir}/${cni_tgz}"
  install -d -m 0755 /usr/libexec/cni
  tar -xzf "${tmpdir}/${cni_tgz}" -C /usr/libexec/cni
fi

log "[1/3] 安装 Conch 定制版 Cloud Hypervisor"
if [ -x /usr/local/bin/cloud-hypervisor ]; then
  info "已存在 /usr/local/bin/cloud-hypervisor，跳过"
else
  case "${arch}" in
    x86_64)  ch_asset="cloud-hypervisor-static" ;;
    aarch64) ch_asset="cloud-hypervisor-static-aarch64" ;;
  esac
  ch_tag="v52.0-conch"
  download "https://github.com/ConchSandbox/cloud-hypervisor/releases/download/${ch_tag}/${ch_asset}" \
    "${tmpdir}/cloud-hypervisor"
  install -m 0755 "${tmpdir}/cloud-hypervisor" /usr/local/bin/cloud-hypervisor
fi

log "[2/3] 安装 conch RPM 并启用 conchd"
install_pkgs conch
install -d -m 0755 /etc/conch/cni/net.d
modprobe erofs || warn "modprobe erofs 失败，请确认内核支持 EROFS"
modprobe vhost_vsock || warn "modprobe vhost_vsock 失败，请确认内核支持 vsock"
systemctl enable --now conchd

log "[3/3] 校验运行条件"
/usr/local/bin/cloud-hypervisor --version
mkfs.erofs --help 2>&1 | grep -- --fsalignblks >/dev/null \
  || warn "mkfs.erofs 不支持 --fsalignblks，请升级 erofs-utils 1.9+"
[ -x /usr/libexec/cni/bridge ] || warn "缺少 CNI 插件 bridge"
[ -x /usr/libexec/cni/host-local ] || warn "缺少 CNI 插件 host-local"
grep -qw erofs /proc/filesystems || warn "内核未加载 EROFS 文件系统"

log "完成。服务状态：systemctl status conchd"
info "Conch 启动需要主机存在 IPv4 默认路由，否则网络池初始化会失败"
