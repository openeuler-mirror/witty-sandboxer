# Firecracker

Firecracker 是极简 MicroVM 监视器（VMM），用于快速启动轻量虚拟机。它本身不是 Docker runtime，而是作为 Kata 的 VMM 使用。

## 安装

```bash
sudo bash install/firecracker.sh
```

脚本从 GitHub Release 下载 `firecracker` 与 `jailer`，安装到 `/usr/local/bin`。可用 `FIRECRACKER_VERSION` 指定版本。

## 验证

```bash
sudo bash verify/firecracker.sh
/usr/local/bin/firecracker --version
```

## OpenSandbox 配置

```toml
[secure_runtime]
type = "firecracker"
k8s_runtime_class = "kata-fc"
```

- Kubernetes RuntimeClass：`kata-fc`（仅 Kubernetes 支持）

## 注意事项

- 需要 `/dev/kvm`；
- 使用前先执行 `install/kata.sh` 安装 Kata；
- `jailer` 用于生产环境的 jail 模式，可选安装。
