# sandbox-image / runtimes

本目录存放沙箱安全运行时的安装脚本、校验脚本与说明文档。

所有脚本与 [docker/setup-docker.sh](../docker/setup-docker.sh) 保持一致：面向 dnf 系发行版（openEuler / Kylin / CentOS 等），需要 root 执行，且当前环境可以访问公网。

## 目录结构

```
runtimes/
├── lib/         公共函数（日志、架构、下载、Docker/containerd 注册）
├── install/     各运行时安装脚本
├── verify/      各运行时状态检查脚本
├── smoke/       各运行时端到端冒烟脚本
├── docs/        各运行时说明文档
├── k8s/         RuntimeClass 说明
├── setup.sh     统一安装入口
└── README.md    本文件
```

## 运行时一览

| 运行时 | 作用 | 安装 | 校验 | Docker runtime | K8s RuntimeClass | `secure_runtime.type` |
| --- | --- | --- | --- | --- | --- | --- |
| gVisor | 用户态内核，系统调用级隔离 | [install/gvisor.sh](install/gvisor.sh) | [verify/gvisor.sh](verify/gvisor.sh) | `runsc` | `gvisor` | `gvisor` |
| Kata Containers | 轻量虚拟机隔离 | [install/kata.sh](install/kata.sh) | [verify/kata.sh](verify/kata.sh) | `kata-runtime` | `kata-qemu` | `kata` |
| Firecracker | 极简 MicroVM，作为 Kata 的 VMM | [install/firecracker.sh](install/firecracker.sh) | [verify/firecracker.sh](verify/firecracker.sh) | — | `kata-fc` | `firecracker` |
| Cloud Hypervisor | Rust VMM，供 Conch / CubeSandbox / Kata 使用 | [install/cloud-hypervisor.sh](install/cloud-hypervisor.sh) | [verify/cloud-hypervisor.sh](verify/cloud-hypervisor.sh) | — | `kata-clh` | — |
| Conch | 基于 Cloud Hypervisor 的沙箱服务（conchd） | [install/conch.sh](install/conch.sh) | [verify/conch.sh](verify/conch.sh) | — | — | — |
| CubeSandbox | Kubernetes 沙箱平台，节点侧为 CubeShim | [install/cube-sandbox.sh](install/cube-sandbox.sh) | [verify/cube-sandbox.sh](verify/cube-sandbox.sh) | — | `cube` | — |

> “—”表示该运行时不是 Docker OCI runtime，或由上层平台直接调度，不通过 `secure_runtime` 切换。

## 一键安装

```bash
sudo bash setup.sh gvisor
sudo bash setup.sh kata
sudo bash setup.sh firecracker
sudo bash setup.sh cloud-hypervisor
sudo bash setup.sh conch
sudo bash setup.sh cube-sandbox
```

不带参数执行 `setup.sh` 会打印支持的运行时列表。

## 状态检查

```bash
sudo bash verify/gvisor.sh
sudo bash verify/kata.sh
sudo bash verify/firecracker.sh
sudo bash verify/cloud-hypervisor.sh
sudo bash verify/conch.sh
sudo bash verify/cube-sandbox.sh
```

## 前置条件

- root 权限，dnf 系发行版；
- 可访问公网（GitHub / Google Storage 等）；
- MicroVM 类运行时（Kata、Firecracker、Cloud Hypervisor、Conch、CubeSandbox）需要宿主机开启 VT-x/AMD-V 并暴露 `/dev/kvm`；
- 安装 Docker 请先执行 `docker/setup-docker.sh`。

## 文档

- [gVisor](docs/gvisor.md)
- [Kata Containers](docs/kata.md)
- [Firecracker](docs/firecracker.md)
- [Cloud Hypervisor](docs/cloud-hypervisor.md)
- [Conch](docs/conch.md)
- [CubeSandbox](docs/cube-sandbox.md)
