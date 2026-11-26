# Cloud Hypervisor

Cloud Hypervisor 是 Rust 实现的轻量虚拟机监视器（VMM），提供静态二进制，适合在容器沙箱场景中快速启动 MicroVM。

## 安装

```bash
sudo bash install/cloud-hypervisor.sh
```

脚本从 GitHub Release 下载 `cloud-hypervisor-static`（x86_64）或 `cloud-hypervisor-static-aarch64`（aarch64），安装到 `/usr/local/bin`。可用 `CLOUD_HYPERVISOR_VERSION` 指定版本。

## 验证

```bash
sudo bash verify/cloud-hypervisor.sh
/usr/local/bin/cloud-hypervisor --version
```

## 使用方

Cloud Hypervisor 不直接对外提供 runtime，而是被下列组件调用：

| 组件 | 说明 |
| --- | --- |
| Conch | conchd 的默认 VMM（需 Conch 定制版 v52.0-conch） |
| CubeSandbox | MicroVM 后端 |
| Kata | RuntimeClass `kata-clh` |

## 注意事项

- 需要 `/dev/kvm`；
- Conch 需要定制版二进制，请使用 `install/conch.sh` 安装；
- 创建 TAP 设备需要 `NET_ADMIN` 能力。
