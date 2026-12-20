# tencent-cloud-cos-derive

`tencent-cloud-cos` 内部使用的过程宏 crate，用于从字段标注生成请求构造与响应解析代码。

生成代码按使用场景选择 COS crate 路径：

- 在 `tencent-cloud-cos` 内部生成 `crate::` 路径
- 在外部 crate 中默认生成 `::tencent_cloud_cos::` 路径
- 可用容器属性 `#[cos(crate = "path::to::cos")]` 显式覆盖，例如重导出场景

业务项目通常无需直接依赖本 crate；若要在外部 crate 中 derive，需同时依赖 `tencent-cloud-cos`。

## 安装

由 `tencent-cloud-cos` 以 path / workspace 依赖引入即可，业务项目通常无需直接依赖本 crate。

```toml
# sdk/cos/Cargo.toml 中已声明
tencent-cloud-cos-derive = { path = "../cos-derive" }
```

## 提供的宏

| 宏 | 作用 |
|----|------|
| `#[derive(CosOptions)]` | 实现 `RequestOptions`：选项 → 请求头 / 查询 / 表单 / body |
| `#[derive(FromResponseHeaders)]` | 实现 `FromResponseHeaders`：响应头 → 结构体 |
| `#[derive(FromHttpResponse)]` | 实现 `FromHttpResponse`：完整 HTTP 响应 → 结构体 |

每个字段须有且仅有一个 `#[cos(...)]` 标注，避免新增字段时遗漏映射。

### `CosOptions` 字段标注

| 标注 | 含义 |
|------|------|
| `#[cos(header = "...")]` | 写入请求头 |
| `#[cos(header_prefix = "...")]` | map 展开为带前缀的请求头 |
| `#[cos(query = "...")]` | 写入查询参数 |
| `#[cos(form = "...")]` | 写入表单字段 |
| `#[cos(form_prefix = "...")]` | map 展开为带前缀的表单字段 |
| `#[cos(body = "xml" \| "raw")]` | XML 或原始 bytes 作为请求体 |
| `#[cos(flatten)]` | 嵌套展开另一组 `RequestOptions` |
| `#[cos(skip)]` | 不参与请求构造 |

### `FromResponseHeaders` 字段标注

| 标注 | 含义 |
|------|------|
| `#[cos(header = "...")]` | 读取响应头并 `FromStr` |
| `#[cos(header_prefix = "...")]` | 收集前缀匹配的响应头到 map |
| `#[cos(flatten)]` / `#[cos(skip)]` | 嵌套解析 / 使用 `Default` |

### `FromHttpResponse` 容器标注

| 标注 | 含义 |
|------|------|
| `#[cos(from_http = "xml")]` | body → XML |
| `#[cos(from_http = "json")]` | body → JSON |
| `#[cos(from_http = "headers")]` | 委托 `FromResponseHeaders` |

## 相关文档

- 对象存储 SDK：`tencent-cloud-cos`
- API 文档：https://docs.rs/tencent-cloud-cos-derive
