#!/bin/bash
###############################################################################
# lib/net.sh
# 网络相关辅助函数：文件下载与 GitHub 版本查询
#
# 需先 source lib/common.sh（使用 info / die）。
###############################################################################

# 下载 URL 到目标文件，失败即退出
download() {
  local url="$1" dest="$2"
  info "下载 ${url}"
  curl -fsSL -o "${dest}" "${url}" || die "下载失败：${url}"
}

# 查询 GitHub 最新 release 的 tag（去掉前缀 v）
# 用法：github_latest_version <owner/repo>
github_latest_version() {
  local repo="$1"
  curl -fsSL "https://api.github.com/repos/${repo}/releases/latest" \
    | sed -n 's/.*"tag_name": *"v\{0,1\}\([^"]*\)".*/\1/p' \
    | head -n 1
}
