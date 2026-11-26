# CubeSandbox

CubeSandbox 以 Kubernetes 为部署形态，节点侧通过 CubeShim（`containerd-shim-cube-rs`）把 containerd 与 MicroVM 生命周期连接起来。它不是 Docker runtime。

## 安装

准备好 CubeSandbox 发布包后：

```bash
sudo CUBE_SHIM_DIR=/path/to/cube-shim/bin bash install/cube-sandbox.sh
```

脚本会：

1. 安装 `containerd-shim-cube-rs`（以及可选的 `cube-runtime`）到 `/usr/local/bin`；
2. 向 `/etc/containerd/config.toml` 注册 runtime `cube`（`runtime_type = "io.containerd.cube.v2"`）；
3. 重启 containerd。

## 验证

```bash
sudo bash verify/cube-sandbox.sh
```

## 配置

```toml
[plugins."io.containerd.grpc.v1.cri".containerd.runtimes.cube]
  runtime_type = "io.containerd.cube.v2"
```

## 注意事项

- 需要 `/dev/kvm`；
- 完整部署还需要 Cubelet、host/guest 内核与 guest image，由官方发布包和 CubeMaster 下发；
- Kubernetes 侧对应 RuntimeClass `cube`。
