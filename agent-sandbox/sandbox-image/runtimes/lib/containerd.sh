#!/bin/bash
###############################################################################
# lib/containerd.sh
# 向 /etc/containerd/config.toml 注册 containerd runtime
#
# 需先 source lib/common.sh（使用 info / die / has_cmd / require_cmd）。
###############################################################################

# 幂等追加 CRI runtime 配置并重启 containerd。
# 用法：register_containerd_runtime <名称> <runtime_type>
#   register_containerd_runtime cube io.containerd.cube.v2
register_containerd_runtime() {
  local name="$1" runtime_type="$2" config="/etc/containerd/config.toml"
  require_cmd containerd
  mkdir -p /etc/containerd

  if [ -f "${config}" ] && grep -q "runtimes\.${name}\]" "${config}"; then
    info "${config} 已存在 runtimes.${name}，跳过"
    return 0
  fi

  if [ ! -f "${config}" ]; then
    info "生成 containerd 默认配置"
    containerd config default > "${config}"
  fi

  {
    echo ""
    echo "# 由 sandbox-image/runtimes/lib/containerd.sh 添加"
    echo "[plugins.\"io.containerd.grpc.v1.cri\".containerd.runtimes.${name}]"
    echo "  runtime_type = \"${runtime_type}\""
  } >> "${config}"
  info "已追加 runtimes.${name}（runtime_type = ${runtime_type}）"

  if has_cmd systemctl; then
    systemctl restart containerd 2>/dev/null || warn "containerd 未运行，启动时会加载新的 runtime"
  fi
}
