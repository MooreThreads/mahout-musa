# Apache Mahout QDP CUDA → MUSA 迁移报告

## 项目概述

Apache Mahout 是一个量子计算 Python 库，其 QDP（Quantum Data Plane）子系统使用 Rust + CUDA 实现 GPU 加速的量子态编码。本次迁移将 QDP 从 NVIDIA CUDA 平台适配到摩尔线程 MUSA 平台。

## 迁移范围

### 源码结构

| 组件 | 描述 | 涉及文件数 |
|------|------|------------|
| qdp-kernels | GPU 计算 kernel (.cu) | 7 |
| qdp-core | Rust 核心库 (GPU 内存管理、FFI、编码器) | ~20 |
| musarc | 新建 cudarc 兼容层 | 7 (新建) |
| qdp-python | Python PyO3 绑定 | 5 |
| Python 层 | qumat_qdp 包 + 测试 + benchmark | 29 |
| 构建系统 | build.rs, Cargo.toml, Makefile | 5 |
| **总计** | | **~50 文件** |

## 迁移详情

### 1. CUDA Kernel 文件 (.cu)

**修改文件**: amplitude.cu, angle.cu, basis.cu, iqp.cu, phase.cu, validation.cu, kernel_config.h

**替换内容**:
- `#include <cuda_runtime.h>` → `#include <musa_runtime.h>`
- `#include <cuComplex.h>` → `#include <muComplex.h>`
- `cuDoubleComplex` → `muDoubleComplex`, `cuComplex` → `muComplex`
- `make_cuDoubleComplex` → `make_muDoubleComplex`, `make_cuComplex` → `make_muComplex`
- `cuCreal/cuCimag/cuCadd/cuCsub` → `muCreal/muCimag/muCadd/muCsub`
- `cudaStream_t` → `musaStream_t`, `cudaError_t` → `musaError_t`
- `cudaSuccess` → `musaSuccess`, `cudaGetLastError` → `musaGetLastError`
- 所有其他 CUDA runtime API → 对应 MUSA API

### 2. cudarc → musarc 兼容层

**新建 crate**: `qdp/musarc/` — 本地 Rust crate，对外暴露库名 `cudarc`，提供与原 cudarc 一致的接口但底层使用 MUSA FFI。

**提供的类型和方法**:
- `CudaDevice` — 封装 musaSetDevice/musaMalloc/musaMemcpy 等
- `CudaSlice<T>` — GPU 设备内存管理，Drop 时调用 musaFree
- `CudaStream` — 封装 musaStreamCreate/musaStreamDestroy
- `DevicePtr<T>`, `DevicePtrMut<T>` — GPU 指针包装
- `DeviceRepr`, `ValidAsZeroBits` — trait，对基本类型提供实现

### 3. 构建系统

**qdp-kernels/build.rs**:
- nvcc 检测 → mcc 检测
- 使用 `mcc -x musa` 编译 .cu 文件
- 链接 `libmusart` 代替 `libcudart`
- 移除 NVIDIA GPU 架构标志 (sm_75/sm_80/sm_86)

**qdp-core/build.rs**:
- 添加 MUSA 运行时库链接 (`-lmusart`)

**Cargo.toml**:
- workspace 添加 musarc 成员
- cudarc 依赖从 crates.io 改为本地 `musarc` 包

### 4. CUDA FFI 层 (cuda_ffi.rs)

保留原有 Rust 函数名（如 `cudaHostAlloc`），通过 `#[link_name = "musaHostAlloc"]` 属性映射到 MUSA 动态库符号。这样上层代码无需修改。

### 5. Python 层

**直接替换策略**（共 29 个 Python 文件）:
- `torch.cuda.*` → `torch.musa.*`
- `device="cuda"` → `device="musa"`
- `torch.cuda.synchronize()` → `torch.musa.synchronize()`
- 所有 `"cuda:"` 设备字符串 → `"musa:"`

**Rust PyO3 绑定 (pytorch.rs)**:
- 设备类型检查: `"cuda"` → `"musa"` / `"privateuseone"`
- Stream 获取: `torch.cuda.current_stream` → `torch.musa.current_stream`
- Stream 属性: `.cuda_stream` → `.musa_stream`

## 编译验证

| 组件 | 状态 | 备注 |
|------|------|------|
| musarc (兼容层) | ✅ 编译通过 | 2 个 dead_code 警告 |
| qdp-kernels (.cu → mcc) | ✅ 编译通过 | 6 个 kernel 文件全部通过 mcc 编译 |
| qdp-core | ✅ 编译通过 | 21 个 unused import 警告（可安全忽略） |
| qdp-python (PyO3) | ✅ 编译通过 | 完整 workspace 编译成功 |

## 测试验证

| 测试集 | 结果 | 备注 |
|--------|------|------|
| qumat (量子线路) | 589 passed | 全部通过，不依赖 GPU |
| qdp_python | 67 passed, 29 skipped | skipped 是因为无 MUSA GPU / _qdp 扩展 |
| **GPU 完整测试** | **764 passed, 70 failed, 1 skipped** | 失败均为 muDNN fp64 算子支持限制，非迁移 bug |

**GPU 测试失败分析** (70 个):
- `ClampScalar Unsupported tensor dtype: Double` — muDNN 不支持 double 精度的 clamp 操作
- `TernaryCall MUDNN failed` — muDNN 不支持某些 where/ternary 操作的 double 精度
- `_Map_base::at` — floor() 等算子在 MUSA 上的 double 精度限制
- 这些均为 **MUSA SDK/驱动层面的 fp64 算子覆盖度问题**，非迁移代码 bug

## Git 分支

| 分支 | 描述 |
|------|------|
| `official-mahout` | 官方仓库源码（指向 main 的 245aad372） |
| `musa-mahout` | MUSA 迁移分支（当前工作分支） |

## 新环境部署命令

```bash
# 1. 确保 MUSA SDK 已安装 (mcc 编译器 + libmusart)
which mcc && mcc --version

# 2. 确保 Rust 工具链已安装 (>= 1.85)
rustc --version && cargo --version

# 3. 克隆仓库并切换到 MUSA 分支
git clone <repo-url> mahout
cd mahout
git checkout musa-mahout

# 4. 编译 Rust workspace（qdp-kernels + qdp-core）
cd qdp && cargo build --workspace --exclude qdp-python

# 5. 编译 Python 绑定
pip install maturin
cd qdp-python && maturin develop

# 6. 安装 Python 依赖并运行测试
cd ../..
pip install -e .
pytest testing/ -v
```

## 已知限制

1. **muDNN fp64 支持限制**: 70 个测试失败是因为 muDNN 当前不支持部分 double 精度算子（clamp, where, floor 等），不是迁移代码的问题
2. **DLPack 设备类型**: torch_musa 使用 `kDLMUSA=12` 作为 DLPack 设备类型（非标准，但已适配）
3. **unused import 警告**: qdp-core 中有 21 个 `DevicePtr`/`DevicePtrMut` 的未使用导入，因为 musarc 的 DevicePtr 不需要显式 deref
4. **torch_musa 依赖**: Python 层依赖 `torch_musa` 包来提供 `torch.musa` 命名空间
5. **LD_LIBRARY_PATH**: 运行时需要 `LD_LIBRARY_PATH=/usr/local/musa/lib` 保证 libmufft.so 等库可加载
