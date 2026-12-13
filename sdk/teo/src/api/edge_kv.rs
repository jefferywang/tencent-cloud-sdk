//! KV 存储相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateEdgeKVNamespace 本接口用于在指定站点下创建 KV 命名空间。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130189>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_edge_kv_namespace(
        &self,
        request: crate::CreateEdgeKVNamespaceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateEdgeKVNamespace", request);
        self.execute_no_data(req).await
    }

    /// DeleteEdgeKVNamespace 本接口用于删除指定的 KV 命名空间。删除后命名空间内的所有键值对数据将被清空且不可恢复。若命名空间正被边缘函数引用，需先解除绑定关系后方可删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130188>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_edge_kv_namespace(
        &self,
        request: crate::DeleteEdgeKVNamespaceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEdgeKVNamespace", request);
        self.execute_no_data(req).await
    }

    /// DescribeEdgeKVNamespaces 查询指定站点下的 KV
    /// 命名空间列表，支持分页、排序和条件过滤。返回命名空间的基本信息、存储容量使用情况以及被引用关系。若查询不到数据，则返回空数组。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130187>
    pub async fn describe_edge_kv_namespaces(
        &self,
        request: crate::DescribeEdgeKVNamespacesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeKVNamespacesResponse>> {
        let req = new_sdk_request("DescribeEdgeKVNamespaces", request);
        self.execute(req).await
    }

    /// EdgeKVDelete 本接口用于删除指定命名空间中的一个或多个键值对数据，支持批量删除。删除后数据不可恢复。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130186>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn edge_kv_delete(
        &self,
        request: crate::EdgeKVDeleteRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EdgeKVDelete", request);
        self.execute_no_data(req).await
    }

    /// EdgeKVGet 本接口用于从指定命名空间中批量读取键的值，支持一次查询最多 20 个键。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130185>
    pub async fn edge_kv_get(
        &self,
        request: crate::EdgeKVGetRequest,
    ) -> SdkResult<SdkResponse<crate::EdgeKVGetResponse>> {
        let req = new_sdk_request("EdgeKVGet", request);
        self.execute(req).await
    }

    /// EdgeKVList 本接口用于列出指定命名空间下的所有键名，支持前缀过滤。通过 Cursor 实现游标遍历，返回下一个游标用于继续查询。适用于遍历命名空间中的所有键。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130184>
    pub async fn edge_kv_list(
        &self,
        request: crate::EdgeKVListRequest,
    ) -> SdkResult<SdkResponse<crate::EdgeKVListResponse>> {
        let req = new_sdk_request("EdgeKVList", request);
        self.execute(req).await
    }

    /// EdgeKVPut 本接口用于向指定命名空间写入键值对数据，支持设置过期时间。若键已存在则覆盖原有值，若不存在则创建新键值对。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130183>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn edge_kv_put(
        &self,
        request: crate::EdgeKVPutRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EdgeKVPut", request);
        self.execute_no_data(req).await
    }

    /// ModifyEdgeKVNamespace 本接口用于修改指定 KV 命名空间的属性信息，当前支持修改命名空间描述。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130182>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_edge_kv_namespace(
        &self,
        request: crate::ModifyEdgeKVNamespaceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyEdgeKVNamespace", request);
        self.execute_no_data(req).await
    }
}
