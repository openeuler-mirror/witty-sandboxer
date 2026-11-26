#!/bin/bash
###############################################################################
# lib/common.sh
# 运行时脚本公共函数：日志、权限、架构、包管理与 KVM 检查
#
# 本文件不单独执行，由 runtimes/ 下各脚本通过 source 引入。
# 与 docker/setup-docker.sh 一致，面向 dnf 系发行版
# （openEuler / Kylin / CentOS 等）。
###############################################################################

set -euo pipefail

log()  { echo "==> $*"; }
info() { echo "    $*"; }
warn() { echo "警告：$*" >&2; }
die()  { echo "错误：$*" >&2; exit 1; }

# 必须 root 执行
require_root() {
  if [ "$(id -u)" -ne 0 ]; then
    die "请使用 root 或 sudo 执行本脚本"
  fi
}

# 归一化架构名，仅返回 x86_64 / aarch64
detect_arch() {
  case "$(uname -m)" in
    x86_64|amd64)  echo "x86_64" ;;
    aarch64|arm64) echo "aarch64" ;;
    *) die "不支持的架构：$(uname -m)（仅支持 x86_64 / aarch64）" ;;
  esac
}

has_cmd() {
  command -v "$1" >/dev/null 2>&1
}

require_cmd() {
  has_cmd "$1" || die "缺少命令：$1"
}

# 本目录脚本统一面向 dnf 系发行版
require_dnf() {
  has_cmd dnf || die "本脚本面向 dnf 系发行版（openEuler / Kylin / CentOS 等）"
}

install_pkgs() {
  require_dnf
  dnf install -y "$@"
}

# MicroVM 类运行时（Kata / Firecracker / Cloud Hypervisor / Conch / CubeSandbox）
# 都需要宿主机 KVM。这里只提示，不阻断安装。
check_kvm() {
  if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    info "/dev/kvm 可用"
  else
    warn "/dev/kvm 不可读写，MicroVM 类运行时将无法启动；请确认已开启 VT-x/AMD-V 并加载 kvm 模块"
  fi
}

# 状态输出，供 verify/ 下脚本使用
report_ok()   { echo "  [可用]   $*"; }
report_miss() { echo "  [未安装] $*"; }
