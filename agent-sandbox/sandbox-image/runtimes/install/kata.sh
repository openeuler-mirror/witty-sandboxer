#!/bin/bash
###############################################################################
# install/kata.sh
# 安装 Kata Containers（MicroVM），并注册为 Docker runtime
#
# 对应 OpenSandbox 配置：secure_runtime.type = "kata"
#   Docker     → runtime 名 kata-runtime
#   Kubernetes → RuntimeClass 名 kata-qemu
#
# 安装优先级：
#   1. 已存在 /opt/kata（来自官方静态包）则直接复用；
#   2. 设置 KATA_VERSION 时，从 GitHub Release 下载 kata-static 包；
#   3. 否则先尝试发行版仓库的 kata-containers 包，失败再查最新版本。
#
# 环境变量：
#   KATA_VERSION  指定版本，例如 4.2.0（不带前缀 v）
#
# 使用：sudo bash install/kata.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/net.sh
source "${SCRIPT_DIR}/../lib/net.sh"
# shellcheck source=../lib/docker.sh
source "${SCRIPT_DIR}/../lib/docker.sh"

require_root
check_kvm

arch="$(detect_arch)"
case "${arch}" in
  x86_64)  kata_arch=amd64 ;;
  aarch64) kata_arch=arm64 ;;
esac

shim="/opt/kata/runtime-rs/bin/containerd-shim-kata-v2"
config="/opt/kata/share/defaults/kata-containers/runtime-rs/configuration-qemu-runtime-rs.toml"

install_pkgs curl tar

if [ -x "${shim}" ]; then
  log "检测到已安装的 Kata runtime-rs，跳过安装"
else
  version="${KATA_VERSION:-}"
  if [ -z "${version}" ]; then
    log "尝试从发行版仓库安装 kata-containers"
    if dnf install -y kata-containers 2>/dev/null; then
      info "已通过 dnf 安装 kata-containers"
    else
      warn "发行版仓库未提供 kata-containers，改用 GitHub Release"
    fi
  fi

  if [ ! -x "${shim}" ]; then
    if [ -z "${version}" ]; then
      log "查询 Kata 最新版本"
      version="$(github_latest_version kata-containers/kata-containers)" \
        || die "无法查询 Kata 版本，请显式设置 KATA_VERSION"
    fi
    [ -n "${version}" ] || die "无法确定 Kata 版本，请设置 KATA_VERSION（例如 4.2.0）"

    tarball="kata-static-${version}-${kata_arch}.tar.zst"
    url="https://github.com/kata-containers/kata-containers/releases/download/${version}/${tarball}"
    tmpdir="$(mktemp -d)"
    trap 'rm -rf "${tmpdir}"' EXIT

    log "下载 Kata ${version}（${kata_arch}）"
    download "${url}" "${tmpdir}/${tarball}"
    has_cmd zstd || install_pkgs zstd
    info "解压 kata-static 到 /（包内自带 /opt/kata 前缀）"
    tar --zstd -xf "${tmpdir}/${tarball}" -C /
  fi
fi

log "注册 Docker runtime 'kata-runtime'"
if [ -x "${shim}" ]; then
  # runtime-rs 通过 containerd shim 工作，需要 runtimeType + ConfigPath
  register_docker_runtime kata-runtime \
    "{\"runtimeType\": \"${shim}\", \"options\": {\"ConfigPath\": \"${config}\"}}"
else
  # 发行版包提供 Go 版 kata-runtime OCI 二进制
  go_bin="$(command -v kata-runtime || true)"
  [ -n "${go_bin}" ] || die "未找到 Kata shim 或 kata-runtime 二进制，安装失败"
  register_docker_runtime kata-runtime "{\"path\": \"${go_bin}\"}"
fi

log "完成。验证：docker run --rm --runtime=kata-runtime busybox uname -r"
info "Kubernetes 场景需创建 RuntimeClass kata-qemu（或使用 kata-deploy）"
