//! 跨接口分组共享的数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize, Serializer};

pub(crate) fn serialize_option_secret<S: Serializer>(
    secret: &Option<SecretString>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match secret {
        Some(value) => serializer.serialize_some(value.expose_secret()),
        None => serializer.serialize_none(),
    }
}

/// cuDNN的版本信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CUDNN {
    /// cuDNN的名字
    #[builder(into)]
    pub name: Option<String>,
    /// cuDNN的版本
    #[builder(into)]
    pub version: Option<String>,
    /// cuDNN的Dev名字
    #[builder(into)]
    pub dev_name: Option<String>,
    /// cuDNN的Doc名字
    #[builder(into)]
    pub doc_name: Option<String>,
}

/// 接入k8s 的认证信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterCredential {
    /// CA 根证书
    pub ca_cert: Option<String>,
    /// 认证用的 Token（敏感，受 [`SecretString`] 保护）
    #[serde(serialize_with = "serialize_option_secret")]
    pub token: Option<SecretString>,
}

impl ClusterCredential {
    /// 暴露集群 Token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> Option<&str> {
        self.token.as_ref().map(ExposeSecret::expose_secret)
    }
}

/// 自定义驱动信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomDriver {
    /// 自定义GPU驱动地址链接
    #[builder(into)]
    pub address: Option<String>,
}

/// 描述了k8s节点数据盘相关配置与信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataDisk {
    /// 云盘类型
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 文件系统(ext3/ext4/xfs)
    #[builder(into)]
    pub file_system: Option<String>,
    /// 云盘大小(G）
    #[builder(into)]
    pub disk_size: Option<i64>,
    /// 是否自动化格式盘并挂载
    #[builder(into)]
    pub auto_format_and_mount: Option<bool>,
    /// 挂载目录
    #[builder(into)]
    pub mount_target: Option<String>,
    /// 挂载设备名或分区名，当且仅当添加已有节点时需要
    #[builder(into)]
    pub disk_partition: Option<String>,
}

/// GPU驱动和CUDA的版本信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DriverVersion {
    /// GPU驱动或者CUDA的名字
    #[builder(into)]
    pub name: Option<String>,
    /// GPU驱动或者CUDA的版本
    #[builder(into)]
    pub version: Option<String>,
}

/// 边缘容器集群master自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeClusterExtraArgs {
    /// kube-apiserver自定义参数，参数格式为\["k1=v1", "k1=v2"\]，
    /// 例如\["max-requests-inflight=500","feature-gates=PodShareProcessNamespace=true,DynamicKubeletConfig=true"\]
    #[builder(into)]
    pub kube_api_server: Option<Vec<String>>,
    /// kube-controller-manager自定义参数
    #[builder(into)]
    pub kube_controller_manager: Option<Vec<String>>,
    /// kube-scheduler自定义参数
    #[builder(into)]
    pub kube_scheduler: Option<Vec<String>>,
}

/// 描述了实例的增强服务启用情况与其设置，如云安全，云监控等实例 Agent
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhancedService {
    /// 开启云安全服务。若不指定该参数，则默认开启云安全服务。
    #[builder(into)]
    pub security_service: Option<RunSecurityServiceEnabled>,
    /// 开启云监控服务。若不指定该参数，则默认开启云监控服务。
    #[builder(into)]
    pub monitor_service: Option<RunMonitorServiceEnabled>,
    /// 开启云自动化助手服务（TencentCloud Automation Tools，TAT）。若不指定该参数，则公共镜像默认开启云自动化助手服务，其他镜像默认不开启云自动化助手服务。
    #[builder(into)]
    pub automation_service: Option<RunAutomationServiceEnabled>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Filter {
    /// 属性名称, 若存在多个Filter时，Filter间的关系为逻辑与（AND）关系。
    #[builder(into)]
    pub name: Option<String>,
    /// 属性值, 若同一个Filter存在多个Values，同一Filter下Values间的关系为逻辑或（OR）关系。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// GPU相关的参数，包括驱动版本，CUDA版本，cuDNN版本以及是否开启MIG
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GPUArgs {
    /// CUDA版本信息
    #[builder(into)]
    pub cuda: Option<DriverVersion>,
    /// cuDNN版本信息
    #[builder(into)]
    pub cudnn: Option<CUDNN>,
    /// 自定义GPU驱动信息
    #[builder(into)]
    pub custom_driver: Option<CustomDriver>,
    /// GPU驱动版本信息
    #[builder(into)]
    pub driver: Option<DriverVersion>,
    /// 是否启用MIG特性
    #[builder(into)]
    pub mig_enable: Option<bool>,
}

/// IP 地址
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPAddress {
    /// Ip 地址的类型。可为 advertise, public 等
    pub r#type: Option<String>,
    /// Ip 地址
    pub ip: Option<String>,
    /// 网络端口
    pub port: Option<u64>,
}

/// 描述了k8s集群相关配置与信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceAdvancedSettings {
    /// 该节点属于podCIDR大小自定义模式时，可指定节点上运行的pod数量上限
    #[builder(into)]
    pub desired_pod_number: Option<i64>,
    /// GPU驱动相关参数,相关的GPU参数获取:<https://cloud.tencent.com/document/api/213/15715>
    #[builder(into)]
    pub gpu_args: Option<GPUArgs>,
    /// base64 编码的用户脚本，在初始化节点之前执行，目前只对添加已有节点生效
    #[builder(into)]
    pub pre_start_user_script: Option<String>,
    /// 节点污点
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 数据盘挂载点, 默认不挂载数据盘. 已格式化的 ext3，ext4，xfs 文件系统的数据盘将直接挂载，其他文件系统或未格式化的数据盘将自动格式化为ext4
    /// (tlinux系统格式化成xfs)并挂载，请注意备份数据! 无数据盘或有多块数据盘的云主机此设置不生效。
    /// 注意：多盘场景请使用下方的DataDisks数据结构，设置对应的云盘类型、云盘大小、挂载路径、是否格式化等信息。
    #[builder(into)]
    pub mount_target: Option<String>,
    /// dockerd --graph 指定值。若未指定此参数，将使用内置默认路径 /var/lib/docker 作为存储根目录。
    #[builder(into)]
    pub docker_graph_path: Option<String>,
    /// base64 编码的用户脚本, 此脚本会在 k8s 组件运行后执行, 需要用户保证脚本的可重入及重试逻辑, 脚本及其生成的日志文件可在节点的 /data/ccs_userscript/
    /// 路径查看, 如果要求节点需要在进行初始化完成后才可加入调度, 可配合 unschedulable 参数使用, 在 userScript 最后初始化完成后, 添加 kubectl
    /// uncordon nodename --kubeconfig=/root/.kube/config 命令使节点加入调度
    #[builder(into)]
    pub user_script: Option<String>,
    /// 设置加入的节点是否参与调度，默认值为0，表示参与调度；非0表示不参与调度, 待节点初始化完成之后, 可执行kubectl uncordon nodename使node加入调度.
    #[builder(into)]
    pub unschedulable: Option<i64>,
    /// 节点Label数组
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 多盘数据盘挂载信息：新建节点时请确保购买CVM的参数传递了购买多个数据盘的信息，如CreateClusterInstances
    /// API的RunInstancesPara下的DataDisks也需要设置购买多个数据盘,
    /// 具体可以参考CreateClusterInstances接口的添加集群节点(多块数据盘)样例；添加已有节点时，请确保填写的分区信息在节点上真实存在
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 节点相关的自定义参数信息
    #[builder(into)]
    pub extra_args: Option<InstanceExtraArgs>,
}

/// 节点自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceExtraArgs {
    /// kubelet自定义参数，参数格式为\["k1=v1", "k1=v2"\]，
    /// 例如\["root-dir=/var/lib/kubelet","feature-gates=PodShareProcessNamespace=true,DynamicKubeletConfig=true"\]
    #[builder(into)]
    pub kubelet: Option<Vec<String>>,
}

/// k8s中标签，一般以数组的方式存在
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Label {
    /// map表中的Name
    #[builder(into)]
    pub name: Option<String>,
    /// map表中的Value
    #[builder(into)]
    pub value: Option<String>,
}

/// 描述了实例登录相关配置与信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LoginSettings {
    /// 实例登录密码。不同操作系统类型密码复杂度限制不一样，具体如下： Linux实例密码必须8到30位，至少包括两项\[a-z\]，\[A-Z\]、\[0-9\] 和 \[( ) \` ~
    /// ! @ # $ % ^ & – = | { } \[ \] : ; ' , . ? / \]中的特殊符号。
    /// Windows实例密码必须12到30位，至少包括三项\[a-z\]，\[A-Z\]，\[0-9\] 和 \[( ) \` ~ ! @ # $ % ^ & – = | { } \[ \]
    /// : ; ' , . ? /\]中的特殊符号。 若不指定该参数，则由系统随机生成密码，并通过站内信方式通知到用户。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "serialize_option_secret")]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 密钥ID列表。关联密钥后，就可以通过对应的私钥来访问实例；KeyId可通过接口[DescribeKeyPairs](https://cloud.tencent.com/document/api/213/15699)获取，密钥与密码不能同时指定，同时Windows操作系统不支持指定密钥。
    #[builder(into)]
    pub key_ids: Option<Vec<String>>,
    /// 保持镜像的原始设置。该参数与Password或KeyIds.N不能同时指定。只有使用自定义镜像、共享镜像或外部导入镜像创建实例时才能指定该参数为true。取值范围：
    /// true：表示保持镜像的登录设置 false：表示不保持镜像的登录设置 默认取值：false。
    #[builder(into)]
    pub keep_image_login: Option<String>,
}

/// 资源删除选项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceDeleteOption {
    /// 资源类型，例如CBS、CLB、CVM
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 集群删除时CBS资源的删除模式：terminate（销毁），retain （保留）。其他资源默认为销毁。
    #[builder(into)]
    pub delete_mode: Option<String>,
    /// 是否跳过开启删除保护的资源，默认false，设置为true时不清理开启了删除保护的资源，clb有终端节点的情况也属于开了删除保护。
    #[builder(into)]
    pub skip_deletion_protection: Option<bool>,
}

/// 描述了 “云自动化助手” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunAutomationServiceEnabled {
    /// 是否开启云自动化助手。取值范围： true：表示开启云自动化助手服务 false：表示不开启云自动化助手服务 默认取值：false。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 描述了 “云监控” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunMonitorServiceEnabled {
    /// 是否开启[云监控](/document/product/248)服务。取值范围： true：表示开启云监控服务 false：表示不开启云监控服务 默认取值：true。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 描述了 “云安全” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunSecurityServiceEnabled {
    /// 是否开启[云安全](/document/product/296)服务。取值范围： true：表示开启云安全服务 false：表示不开启云安全服务 默认取值：true。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 运行时配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuntimeConfig {
    /// 运行时类型，支持的类型有 docker、containerd
    #[builder(into)]
    pub runtime_type: Option<String>,
    /// 运行时版本，参考：<https://cloud.tencent.com/document/api/457/105241>
    #[builder(into)]
    pub runtime_version: Option<String>,
}

/// 超级节点上的资源统计
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SuperNodeResource {
    /// 节点名称，此字段在出参中有效。
    #[builder(into)]
    pub node_name: Option<String>,
    /// 节点上的资源总数，QuotaType为 exact 时，表示创建指定规格的精确配额数量。
    #[builder(into)]
    pub num: Option<u64>,
    /// 节点上的总核数，QuotaType为 exact 时表示指定规格的核数。
    #[builder(into)]
    pub cpu: Option<f64>,
    /// 节点上的总内存数，QuotaType为 exact 时表示指定规格的内存，单位：Gi
    #[builder(into)]
    pub memory: Option<f64>,
    /// 节点上的总 GPU 卡数，QuotaType为 exact 时表示指定规格的GPU卡数。
    #[builder(into)]
    pub gpu: Option<f64>,
    /// 节点资源的配额类型，exact表示精确配额，fuzzy 表示模糊配额。
    #[builder(into)]
    pub quota_type: Option<String>,
    /// 配额的计费类型，PREPAID表示包月，POSTPAID_BY_HOUR表示按量。
    #[builder(into)]
    pub charge_type: Option<String>,
    /// QuotaType为 exact 时，此字段有效，表示精确配额的资源类型。
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 置放群组 ID，QuotaType为 exact 时有效，表示购买的精确配额需满足置放群组。可通过 [DescribeDisasterRecoverGroups](https://cloud.tencent.com/document/product/213/17810) 接口返回值中的DisasterRecoverGroupId获取。
    #[builder(into)]
    pub disaster_recover_group_id: Option<String>,
    /// 定价类型
    #[builder(into)]
    pub price_type: Option<String>,
}

/// 标签绑定的资源类型，当前支持类型："cluster"
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Tag {
    /// 标签键
    #[builder(into)]
    pub key: Option<String>,
    /// 标签值
    #[builder(into)]
    pub value: Option<String>,
}

/// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到云主机实例。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagSpecification {
    /// 标签绑定的资源类型，当前支持类型："cluster"
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 标签对列表
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// kubernetes Taint
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Taint {
    /// Key
    #[builder(into)]
    pub key: Option<String>,
    /// Value
    #[builder(into)]
    pub value: Option<String>,
    /// Effect
    #[builder(into)]
    pub effect: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskStepInfo {
    /// 步骤名称
    pub step: Option<String>,
    /// 生命周期 pending : 步骤未开始 running: 步骤执行中 success: 步骤成功完成 failed: 步骤失败
    pub life_state: Option<String>,
    /// 步骤开始时间
    pub start_at: Option<String>,
    /// 步骤结束时间
    pub end_at: Option<String>,
    /// 若步骤生命周期为failed,则此字段显示错误信息
    pub failed_msg: Option<String>,
}
