# Kubernetes RuntimeClass 说明

本目录给出各运行时在 Kubernetes 中对应的 RuntimeClass，与 OpenSandbox 的 `secure_runtime` 映射保持一致。

| 运行时 | RuntimeClass | handler（containerd runtime） | `secure_runtime.type` |
| --- | --- | --- | --- |
| gVisor | `gvisor` | `runsc` | `gvisor` |
| Kata Containers | `kata-qemu` | `kata-qemu` | `kata` |
| Firecracker | `kata-fc` | `kata-fc` | `firecracker` |
| Cloud Hypervisor | `kata-clh` | `kata-clh` | — |
| CubeSandbox | `cube` | `cube` | — |

## 示例

```yaml
apiVersion: node.k8s.io/v1
kind: RuntimeClass
metadata:
  name: gvisor
handler: runsc
---
apiVersion: node.k8s.io/v1
kind: RuntimeClass
metadata:
  name: kata-qemu
handler: kata-qemu
---
apiVersion: node.k8s.io/v1
kind: RuntimeClass
metadata:
  name: kata-fc
handler: kata-fc
```

```bash
kubectl apply -f runtimeclasses.yaml
```

## 注意事项

- `handler` 必须与节点上 containerd 的 runtime 名称一致，否则 Pod 会停在 `ContainerCreating`；
- Kata 系列 RuntimeClass 推荐由 kata-deploy 统一创建，避免手工维护；
- 创建 Pod 时通过 `runtimeClassName` 指定即可。
