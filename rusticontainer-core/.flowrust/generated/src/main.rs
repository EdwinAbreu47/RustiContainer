#![allow(unused_imports, dead_code)]
use std::collections::HashMap;
use std::sync::Arc;
use axum::{Json, Router, extract::{Path, State}, http::StatusCode, routing::{delete, get, patch, post}};
use flowrust_runtime::prelude::*;
use sea_orm::{ActiveModelTrait, ColumnTrait, ConnectionTrait, Database, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use axum::body::{Body, Bytes};
use axum::response::{Html, Response};
use flowrust_runtime::jobs::DatabaseJobStore;
use rusticontainer_driver::{driver_start, driver_start_with_layers, driver_start_with_options, driver_start_full, driver_start_prod, driver_is_pid_alive, driver_stop, driver_status, driver_read_logs, collect_system_metrics, import_oci_archive, save_and_import_oci_bytes, pull_oci_image, pull_oci_image_bundle, is_ui_enabled, ui_index_html, ui_styles_css, ui_app_js, ui_i18n_js, ui_logo_png, ui_logo_light_png, ui_logo_dark_png, network_list_hosts, network_allocate_stack, wait_service_healthy, NetworkLease, resolve_container_proxy_host, proxy_forward_http, volume_create, volume_delete, build_dockerfile_image, build_dockerfile_image_with_base, export_oci_image_bytes, prometheus_container_line, exec_container_command, parse_compose_services, export_compose_to_k8s, scout_scan_layer, hub_search_images, HubRepoResult, ScoutReport, microvm_capabilities, MicroVmCapabilities, signing_generate_keypair, signing_sign_digest, signing_verify_digest, policy_apply_json, policy_check_egress, policy_allow_egress, policy_egress_events, EgressAuditRecord, vault_encrypt_secret, vault_decrypt_secret, vault_stage_runtime_secrets, vault_cleanup_runtime_secrets, volume_backup_create, volume_backup_restore, proxy_issue_tls_cert, proxy_store_acme_token, proxy_get_acme_token};
use sea_orm::Condition;
use sea_orm::QueryOrder;
use std::time::{SystemTime, UNIX_EPOCH};
use std::env;
use std::time::Duration;
use tokio::time::sleep;

pub mod container {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "containers")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub image: String,
        pub status: String,
        pub command: String,
        pub cpu_limit: f64,
        pub memory_limit_mb: i64,
        pub ports_json: String,
        pub env_json: String,
        pub volumes_json: String,
        pub security_profile: String,
        pub pid: i64,
        pub restart_policy: String,
        pub created_at: String,
        pub started_at: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("Container not found"))
        }
    }
}
pub type Container = container::Entity;
pub type ContainerModel = container::Model;
pub type ContainerColumn = container::Column;
pub type ContainerActiveModel = container::ActiveModel;

pub mod image_layer {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "image_layers")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub tag: String,
        #[sea_orm(unique)]
        pub digest: String,
        pub size_bytes: i64,
        pub local_path: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ImageLayer not found"))
        }
    }
}
pub type ImageLayer = image_layer::Entity;
pub type ImageLayerModel = image_layer::Model;
pub type ImageLayerColumn = image_layer::Column;
pub type ImageLayerActiveModel = image_layer::ActiveModel;

pub mod image_config {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "image_configs")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub tag: String,
        pub default_command: String,
        pub default_env_json: String,
        pub working_dir: String,
        pub exposed_ports_json: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ImageConfig not found"))
        }
    }
}
pub type ImageConfig = image_config::Entity;
pub type ImageConfigModel = image_config::Model;
pub type ImageConfigColumn = image_config::Column;
pub type ImageConfigActiveModel = image_config::ActiveModel;

pub mod container_log {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "container_logs")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub container_id: i64,
        pub stream: String,
        pub message: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ContainerLog not found"))
        }
    }
}
pub type ContainerLog = container_log::Entity;
pub type ContainerLogModel = container_log::Model;
pub type ContainerLogColumn = container_log::Column;
pub type ContainerLogActiveModel = container_log::ActiveModel;

pub mod container_event {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "container_events")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub container_id: i64,
        pub action: String,
        pub detail: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ContainerEvent not found"))
        }
    }
}
pub type ContainerEvent = container_event::Entity;
pub type ContainerEventModel = container_event::Model;
pub type ContainerEventColumn = container_event::Column;
pub type ContainerEventActiveModel = container_event::ActiveModel;

pub mod container_snapshot {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "container_snapshots")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub container_id: i64,
        pub label: String,
        pub config_json: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ContainerSnapshot not found"))
        }
    }
}
pub type ContainerSnapshot = container_snapshot::Entity;
pub type ContainerSnapshotModel = container_snapshot::Model;
pub type ContainerSnapshotColumn = container_snapshot::Column;
pub type ContainerSnapshotActiveModel = container_snapshot::ActiveModel;

pub mod proxy_route {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "proxy_routes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub path_prefix: String,
        pub container_id: i64,
        pub target_port: i64,
        pub enabled: bool,
        pub domain: Option<String>,
        pub tls_enabled: bool,
        pub tls_mode: String,
        pub auto_wake: bool,
        pub idle_timeout_secs: i64,
        pub last_request_at: Option<String>,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ProxyRoute not found"))
        }
    }
}
pub type ProxyRoute = proxy_route::Entity;
pub type ProxyRouteModel = proxy_route::Model;
pub type ProxyRouteColumn = proxy_route::Column;
pub type ProxyRouteActiveModel = proxy_route::ActiveModel;

pub mod volume {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "volumes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub mount_path: String,
        pub driver: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("Volume not found"))
        }
    }
}
pub type Volume = volume::Entity;
pub type VolumeModel = volume::Model;
pub type VolumeColumn = volume::Column;
pub type VolumeActiveModel = volume::ActiveModel;

pub mod compose_stack {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "compose_stacks")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub yaml_content: String,
        pub status: String,
        pub services_count: i64,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ComposeStack not found"))
        }
    }
}
pub type ComposeStack = compose_stack::Entity;
pub type ComposeStackModel = compose_stack::Model;
pub type ComposeStackColumn = compose_stack::Column;
pub type ComposeStackActiveModel = compose_stack::ActiveModel;

pub mod image_signature {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "image_signatures")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub image_layer_id: i64,
        pub digest: String,
        pub public_key_hex: String,
        pub signature_hex: String,
        pub verified: bool,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("ImageSignature not found"))
        }
    }
}
pub type ImageSignature = image_signature::Entity;
pub type ImageSignatureModel = image_signature::Model;
pub type ImageSignatureColumn = image_signature::Column;
pub type ImageSignatureActiveModel = image_signature::ActiveModel;

pub mod agent_sandbox {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "agent_sandboxes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub agent_type: String,
        pub container_id: i64,
        pub isolation_mode: String,
        pub policy_json: String,
        pub status: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("AgentSandbox not found"))
        }
    }
}
pub type AgentSandbox = agent_sandbox::Entity;
pub type AgentSandboxModel = agent_sandbox::Model;
pub type AgentSandboxColumn = agent_sandbox::Column;
pub type AgentSandboxActiveModel = agent_sandbox::ActiveModel;

pub mod secret_entry {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "secrets_vault")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        #[sea_orm(unique)]
        pub name: String,
        pub ciphertext_hex: String,
        pub nonce_hex: String,
        pub container_id: Option<i64>,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("SecretEntry not found"))
        }
    }
}
pub type SecretEntry = secret_entry::Entity;
pub type SecretEntryModel = secret_entry::Model;
pub type SecretEntryColumn = secret_entry::Column;
pub type SecretEntryActiveModel = secret_entry::ActiveModel;

pub mod volume_backup {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "volume_backups")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub volume_name: String,
        pub archive_path: String,
        pub size_bytes: i64,
        pub sha256: String,
        pub encrypted: bool,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("VolumeBackup not found"))
        }
    }
}
pub type VolumeBackup = volume_backup::Entity;
pub type VolumeBackupModel = volume_backup::Model;
pub type VolumeBackupColumn = volume_backup::Column;
pub type VolumeBackupActiveModel = volume_backup::ActiveModel;

pub mod egress_event {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};
    use flowrust_runtime::prelude::{DateTime, Utc};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "egress_events")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub sandbox_id: i64,
        pub container_name: String,
        pub destination_host: String,
        pub port: i64,
        pub action: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    impl Entity {
        pub async fn get_or_404(db: &sea_orm::DatabaseConnection, id: i64) -> Result<Model, flowrust_runtime::error::ApiError> {
            Self::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(|| flowrust_runtime::error::ApiError::not_found("EgressEvent not found"))
        }
    }
}
pub type EgressEvent = egress_event::Entity;
pub type EgressEventModel = egress_event::Model;
pub type EgressEventColumn = egress_event::Column;
pub type EgressEventActiveModel = egress_event::ActiveModel;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerDto {
    pub id: i64,
    pub name: String,
    pub image: String,
    pub status: String,
    pub command: String,
    pub cpu_limit: f64,
    pub memory_limit_mb: i64,
    pub ports_json: String,
    pub env_json: String,
    pub volumes_json: String,
    pub security_profile: String,
    pub pid: i64,
    pub restart_policy: String,
    pub created_at: String,
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerLogDto {
    pub id: i64,
    pub container_id: i64,
    pub stream: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerEventDto {
    pub id: i64,
    pub container_id: i64,
    pub action: String,
    pub detail: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageLayerDto {
    pub id: i64,
    pub tag: String,
    pub digest: String,
    pub size_bytes: i64,
    pub local_path: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageConfigDto {
    pub id: i64,
    pub tag: String,
    pub default_command: String,
    pub default_env_json: String,
    pub working_dir: String,
    pub exposed_ports_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerRuntimeDto {
    pub name: String,
    pub running: bool,
    pub pid: i64,
    pub cpu_percent: f64,
    pub memory_mb: f64,
    pub driver_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerSnapshotDto {
    pub id: i64,
    pub container_id: i64,
    pub label: String,
    pub config_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyRouteDto {
    pub id: i64,
    pub name: String,
    pub path_prefix: String,
    pub container_id: i64,
    pub target_port: i64,
    pub enabled: bool,
    pub domain: Option<String>,
    pub tls_enabled: bool,
    pub tls_mode: String,
    pub auto_wake: bool,
    pub idle_timeout_secs: i64,
    pub last_request_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretEntryDto {
    pub id: i64,
    pub name: String,
    pub container_id: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeBackupDto {
    pub id: i64,
    pub volume_name: String,
    pub archive_path: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub encrypted: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EgressEventDto {
    pub id: i64,
    pub sandbox_id: i64,
    pub container_name: String,
    pub destination_host: String,
    pub port: i64,
    pub action: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeDto {
    pub id: i64,
    pub name: String,
    pub mount_path: String,
    pub driver: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeStackDto {
    pub id: i64,
    pub name: String,
    pub yaml_content: String,
    pub status: String,
    pub services_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecOutputDto {
    pub exit_code: i64,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageSignatureDto {
    pub id: i64,
    pub image_layer_id: i64,
    pub digest: String,
    pub public_key_hex: String,
    pub signature_hex: String,
    pub verified: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSandboxDto {
    pub id: i64,
    pub name: String,
    pub agent_type: String,
    pub container_id: i64,
    pub isolation_mode: String,
    pub policy_json: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStatsDto {
    pub cpu_usage_percent: f64,
    pub memory_used_mb: i64,
    pub memory_total_mb: i64,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub os_name: String,
    pub driver_mode: String,
    pub containers_total: i64,
    pub containers_running: i64,
    pub containers_stopped: i64,
}

fn to_container_dto(m: ContainerModel) -> ContainerDto {
    return ContainerDto { id: m.id, name: m.name, image: m.image, status: m.status, command: m.command, cpu_limit: m.cpu_limit, memory_limit_mb: m.memory_limit_mb, ports_json: m.ports_json, env_json: m.env_json, volumes_json: m.volumes_json, security_profile: m.security_profile, pid: m.pid, restart_policy: m.restart_policy, created_at: m.created_at, started_at: m.started_at };
}

fn to_container_log_dto(m: ContainerLogModel) -> ContainerLogDto {
    return ContainerLogDto { id: m.id, container_id: m.container_id, stream: m.stream, message: m.message, created_at: m.created_at };
}

fn to_container_event_dto(m: ContainerEventModel) -> ContainerEventDto {
    return ContainerEventDto { id: m.id, container_id: m.container_id, action: m.action, detail: m.detail, created_at: m.created_at };
}

fn to_image_layer_dto(m: ImageLayerModel) -> ImageLayerDto {
    return ImageLayerDto { id: m.id, tag: m.tag, digest: m.digest, size_bytes: m.size_bytes, local_path: m.local_path, created_at: m.created_at };
}

fn to_image_config_dto(m: ImageConfigModel) -> ImageConfigDto {
    return ImageConfigDto { id: m.id, tag: m.tag, default_command: m.default_command, default_env_json: m.default_env_json, working_dir: m.working_dir, exposed_ports_json: m.exposed_ports_json, created_at: m.created_at };
}

fn to_container_snapshot_dto(m: ContainerSnapshotModel) -> ContainerSnapshotDto {
    return ContainerSnapshotDto { id: m.id, container_id: m.container_id, label: m.label, config_json: m.config_json, created_at: m.created_at };
}

fn to_proxy_route_dto(m: ProxyRouteModel) -> ProxyRouteDto {
    return ProxyRouteDto { id: m.id, name: m.name, path_prefix: m.path_prefix, container_id: m.container_id, target_port: m.target_port, enabled: m.enabled, domain: m.domain, tls_enabled: m.tls_enabled, tls_mode: m.tls_mode, auto_wake: m.auto_wake, idle_timeout_secs: m.idle_timeout_secs, last_request_at: m.last_request_at, created_at: m.created_at };
}

fn to_secret_entry_dto(m: SecretEntryModel) -> SecretEntryDto {
    return SecretEntryDto { id: m.id, name: m.name, container_id: m.container_id, created_at: m.created_at };
}

fn to_volume_backup_dto(m: VolumeBackupModel) -> VolumeBackupDto {
    return VolumeBackupDto { id: m.id, volume_name: m.volume_name, archive_path: m.archive_path, size_bytes: m.size_bytes, sha256: m.sha256, encrypted: m.encrypted, created_at: m.created_at };
}

fn to_egress_event_dto(m: EgressEventModel) -> EgressEventDto {
    return EgressEventDto { id: m.id, sandbox_id: m.sandbox_id, container_name: m.container_name, destination_host: m.destination_host, port: m.port, action: m.action, created_at: m.created_at };
}

fn to_volume_dto(m: VolumeModel) -> VolumeDto {
    return VolumeDto { id: m.id, name: m.name, mount_path: m.mount_path, driver: m.driver, created_at: m.created_at };
}

fn to_compose_stack_dto(m: ComposeStackModel) -> ComposeStackDto {
    return ComposeStackDto { id: m.id, name: m.name, yaml_content: m.yaml_content, status: m.status, services_count: m.services_count, created_at: m.created_at };
}

fn to_image_signature_dto(m: ImageSignatureModel) -> ImageSignatureDto {
    return ImageSignatureDto { id: m.id, image_layer_id: m.image_layer_id, digest: m.digest, public_key_hex: m.public_key_hex, signature_hex: m.signature_hex, verified: m.verified, created_at: m.created_at };
}

fn to_agent_sandbox_dto(m: AgentSandboxModel) -> AgentSandboxDto {
    return AgentSandboxDto { id: m.id, name: m.name, agent_type: m.agent_type, container_id: m.container_id, isolation_mode: m.isolation_mode, policy_json: m.policy_json, status: m.status, created_at: m.created_at };
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateContainerDto {
    pub name: String,
    pub image: String,
    pub command: Option<String>,
    pub cpu_limit: Option<f64>,
    pub memory_limit_mb: Option<i64>,
    pub ports_json: Option<String>,
    pub env_json: Option<String>,
    pub volumes_json: Option<String>,
    pub security_profile: Option<String>,
    pub network_mode: Option<String>,
    pub restart_policy: Option<String>,
}

pub struct CreateContainerValidator;

impl CreateContainerValidator {
    pub fn validate(model: &CreateContainerDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for CreateContainerDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")), "El nombre del contenedor no puede contener espacios").with_message("El nombre debe tener entre 2 y 64 caracteres sin espacios");
        __validator.rule_for("image", &self.image).not_empty().min_len(2).max_len(180).with_message("La imagen es obligatoria (2-180 caracteres)");
        __validator.finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateContainerDto {
    pub command: Option<String>,
    pub cpu_limit: Option<f64>,
    pub memory_limit_mb: Option<i64>,
    pub ports_json: Option<String>,
    pub env_json: Option<String>,
    pub volumes_json: Option<String>,
    pub security_profile: Option<String>,
    pub network_mode: Option<String>,
    pub restart_policy: Option<String>,
}

pub struct UpdateContainerValidator;

impl UpdateContainerValidator {
    pub fn validate(model: &UpdateContainerDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for UpdateContainerDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        if self.cpu_limit.is_some() {
            __validator.rule_for("cpu_limit", &self.cpu_limit).must(|v| v.unwrap_or(0.5 + 0.5) >= 0.01 && v.unwrap_or(0.5 + 0.5) <= 128.5, "cpu_limit debe estar entre 0.01 y 128.0");
        }
        if self.memory_limit_mb.is_some() {
            __validator.rule_for("memory_limit_mb", &self.memory_limit_mb).must(|v| v.unwrap_or(128) >= 16 && v.unwrap_or(128) <= 1048576, "memory_limit_mb debe estar entre 16 y 1048576 MiB");
        }
        __validator.finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerListQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecCommandDto {
    pub command: String,
}

pub struct ExecCommandValidator;

impl ExecCommandValidator {
    pub fn validate(model: &ExecCommandDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for ExecCommandDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("command", &self.command).not_empty().with_message("El comando a ejecutar es obligatorio");
        __validator.finish()
    }
}

fn current_timestamp() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

async fn record_container_event(db: Arc<DatabaseConnection>, cid: i64, action: String, detail: String) -> Result<(), ApiError> {
    let ev = ContainerEventActiveModel { container_id: Set(cid), action: Set(action), detail: Set(detail), created_at: Set(current_timestamp()), ..Default::default() };
    let _saved = ev.insert(db.as_ref()).await?;
    return Ok(());
}

async fn record_container_log(db: Arc<DatabaseConnection>, cid: i64, stream: String, message: String) -> Result<(), ApiError> {
    let log = ContainerLogActiveModel { container_id: Set(cid), stream: Set(stream), message: Set(message), created_at: Set(current_timestamp()), ..Default::default() };
    let _saved = log.insert(db.as_ref()).await?;
    return Ok(());
}

async fn resolve_image_layers(db: Arc<DatabaseConnection>, image_tag: String) -> Result<Vec<String>, ApiError> {
    let layers = ImageLayer::find().filter(ImageLayerColumn::Tag.eq(image_tag)).order_by_asc(ImageLayerColumn::Id).all(db.as_ref()).await?;
    let mut paths: Vec<String> = vec![];
    for l in layers {
        paths.push(l.local_path);
    }
    return Ok(paths);
}

fn status_filter_cond(st: Option<String>) -> Condition {
    if st.is_none() {
        return Condition::all();
    }
    return Condition::all().add(ContainerColumn::Status.eq(st.unwrap()));
}

fn merge_network_mode_env(env: String, network_mode: Option<String>) -> String {
    if network_mode.is_none() {
        return env;
    }
    let nm = network_mode.unwrap_or("bridge".to_string());
    if env.trim() == "{}" || env.trim().is_empty() {
        return format!("{{\"RUSTICONTAINER_NETWORK_MODE\":\"{}\"}}", nm);
    }
    if env.ends_with("}") {
        let prefix = env.trim_end_matches("}");
        return format!("{},\"RUSTICONTAINER_NETWORK_MODE\":\"{}\"}}", prefix, nm);
    }
    return env;
}

fn merge_workdir_env(env: String, workdir: String) -> String {
    if workdir.trim().is_empty() || workdir.trim() == "/" {
        return env;
    }
    if env.trim() == "{}" || env.trim().is_empty() {
        return format!("{{\"RUSTICONTAINER_WORKDIR\":\"{}\"}}", workdir);
    }
    if env.ends_with("}") {
        let prefix = env.trim_end_matches("}");
        return format!("{},\"RUSTICONTAINER_WORKDIR\":\"{}\"}}", prefix, workdir);
    }
    return env;
}

pub mod container_routes {
    use super::*;

    pub async fn list_containers(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<ContainerListQuery>) -> ApiResult<Page<ContainerDto>> {
        let _ = run_healthcheck_and_heal(state.db.clone()).await;
        let sel = Container::find().filter(status_filter_cond(q.status.clone())).order_by_desc(ContainerColumn::Id);
        let pq = PageQuery { page: q.page, per_page: q.per_page };
        let page = paginate_select(sel, state.db.as_ref(), &pq).await?;
        return ok(page.map(|c| to_container_dto(c)));
    }

    pub async fn create_container(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<CreateContainerDto>) -> ApiCreated<ContainerDto> {
        let cpu = dto.cpu_limit.unwrap_or(0.5 + 0.5);
        let mem = dto.memory_limit_mb.unwrap_or(256);
        if cpu < 0.01 || cpu > 128.5 {
            return Err(ApiError::validation("cpu_limit", "cpu_limit debe estar entre 0.01 y 128.0"));
        }
        if mem < 16 || mem > 1048576 {
            return Err(ApiError::validation("memory_limit_mb", "memory_limit_mb debe estar entre 16 y 1048576 MiB"));
        }
        let now = current_timestamp();
        let img_cfg_opt = ImageConfig::find().filter(ImageConfigColumn::Tag.eq(dto.image.clone())).one(state.db.as_ref()).await?;
        let default_cmd = img_cfg_opt.as_ref().map(|c| c.default_command.clone()).unwrap_or("/bin/sh".to_string());
        let default_env = img_cfg_opt.as_ref().map(|c| c.default_env_json.clone()).unwrap_or("{}".to_string());
        let img_wd = img_cfg_opt.as_ref().map(|c| c.working_dir.clone()).unwrap_or("/".to_string());
        let cmd = dto.command.clone().unwrap_or(default_cmd);
        let ports = dto.ports_json.clone().unwrap_or("[]".to_string());
        let base_env = dto.env_json.clone().unwrap_or(default_env);
        let vols = dto.volumes_json.clone().unwrap_or("[]".to_string());
        let sec = dto.security_profile.clone().unwrap_or("default".to_string());
        let rp = dto.restart_policy.clone().unwrap_or("unless-stopped".to_string());
        if sec != "default" && sec != "relaxed" {
            return Err(ApiError::validation("security_profile", "security_profile debe ser 'default' o 'relaxed'"));
        }
        if rp != "no" && rp != "always" && rp != "unless-stopped" {
            return Err(ApiError::validation("restart_policy", "restart_policy debe ser 'no', 'always' o 'unless-stopped'"));
        }
        if dto.network_mode.is_some() {
            let nm = dto.network_mode.clone().unwrap_or("bridge".to_string());
            if nm != "bridge" && nm != "host" && nm != "none" {
                return Err(ApiError::validation("network_mode", "network_mode debe ser 'bridge', 'host' o 'none'"));
            }
        }
        let env_with_net = merge_network_mode_env(base_env, dto.network_mode.clone());
        let env = merge_workdir_env(env_with_net, img_wd);
        let model = ContainerActiveModel { name: Set(dto.name), image: Set(dto.image), status: Set("created".to_string()), command: Set(cmd), cpu_limit: Set(cpu), memory_limit_mb: Set(mem), ports_json: Set(ports), env_json: Set(env), volumes_json: Set(vols), security_profile: Set(sec), pid: Set(0), restart_policy: Set(rp), created_at: Set(now), started_at: Set(None), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        record_container_event(state.db.clone(), saved.id, "created".to_string(), format!("Contenedor {} creado", saved.name)).await?;
        return created_msg(to_container_dto(saved), "Contenedor creado");
    }

    pub async fn get_container(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ContainerDto> {
        let item = Container::get_or_404(state.db.as_ref(), id).await?;
        return ok(to_container_dto(item));
    }

    pub async fn update_container(State(ref state): State<AppState>, Path(id): Path<i64>, ValidatedJson(dto): ValidatedJson<UpdateContainerDto>) -> ApiResult<ContainerDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let sec = dto.security_profile.clone().unwrap_or(existing.security_profile);
        if sec != "default" && sec != "relaxed" {
            return Err(ApiError::validation("security_profile", "security_profile debe ser 'default' o 'relaxed'"));
        }
        let active = ContainerActiveModel { id: Set(existing.id), name: Set(existing.name), image: Set(existing.image), status: Set(existing.status), command: Set(dto.command.clone().unwrap_or(existing.command)), cpu_limit: Set(dto.cpu_limit.unwrap_or(existing.cpu_limit)), memory_limit_mb: Set(dto.memory_limit_mb.unwrap_or(existing.memory_limit_mb)), ports_json: Set(dto.ports_json.clone().unwrap_or(existing.ports_json)), env_json: Set(dto.env_json.clone().unwrap_or(existing.env_json)), volumes_json: Set(dto.volumes_json.clone().unwrap_or(existing.volumes_json)), security_profile: Set(sec), pid: Set(existing.pid), restart_policy: Set(dto.restart_policy.clone().unwrap_or(existing.restart_policy)), created_at: Set(existing.created_at), started_at: Set(existing.started_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        record_container_event(state.db.clone(), id, "updated".to_string(), "Configuración actualizada".to_string()).await?;
        return ok_msg(to_container_dto(updated), "Contenedor actualizado");
    }

    pub async fn start_container(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ContainerDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let layers = resolve_image_layers(state.db.clone(), existing.image.clone()).await?;
        let rt = driver_start_prod(existing.name.clone(), existing.command.clone(), existing.cpu_limit, existing.memory_limit_mb, existing.env_json.clone(), layers, existing.security_profile.clone(), existing.volumes_json.clone(), existing.ports_json.clone()).map_err(|e| ApiError::internal(e))?;
        let now = current_timestamp();
        let active = ContainerActiveModel { id: Set(existing.id), name: Set(existing.name), image: Set(existing.image), status: Set("running".to_string()), command: Set(existing.command), cpu_limit: Set(existing.cpu_limit), memory_limit_mb: Set(existing.memory_limit_mb), ports_json: Set(existing.ports_json), env_json: Set(existing.env_json), volumes_json: Set(existing.volumes_json), security_profile: Set(existing.security_profile), pid: Set(rt.pid), restart_policy: Set(existing.restart_policy), created_at: Set(existing.created_at), started_at: Set(Some(now)), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        record_container_event(state.db.clone(), id, "started".to_string(), format!("Contenedor iniciado (PID {}, driver {})", rt.pid, rt.driver_mode)).await?;
        record_container_log(state.db.clone(), id, "stdout".to_string(), format!("Container {} started (PID {})", updated.name, rt.pid)).await?;
        return ok_msg(to_container_dto(updated), "Contenedor iniciado");
    }

    pub async fn stop_container(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ContainerDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let _ = driver_stop(existing.name.clone()).map_err(|e| ApiError::internal(e))?;
        let active = ContainerActiveModel { id: Set(existing.id), name: Set(existing.name), image: Set(existing.image), status: Set("stopped".to_string()), command: Set(existing.command), cpu_limit: Set(existing.cpu_limit), memory_limit_mb: Set(existing.memory_limit_mb), ports_json: Set(existing.ports_json), env_json: Set(existing.env_json), volumes_json: Set(existing.volumes_json), security_profile: Set(existing.security_profile), pid: Set(0), restart_policy: Set(existing.restart_policy), created_at: Set(existing.created_at), started_at: Set(existing.started_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        record_container_event(state.db.clone(), id, "stopped".to_string(), "Contenedor detenido".to_string()).await?;
        record_container_log(state.db.clone(), id, "stdout".to_string(), format!("Container {} stopped", updated.name)).await?;
        return ok_msg(to_container_dto(updated), "Contenedor detenido");
    }

    pub async fn restart_container(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ContainerDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let _ = driver_stop(existing.name.clone());
        let layers = resolve_image_layers(state.db.clone(), existing.image.clone()).await?;
        let rt = driver_start_prod(existing.name.clone(), existing.command.clone(), existing.cpu_limit, existing.memory_limit_mb, existing.env_json.clone(), layers, existing.security_profile.clone(), existing.volumes_json.clone(), existing.ports_json.clone()).map_err(|e| ApiError::internal(e))?;
        let now = current_timestamp();
        let active = ContainerActiveModel { id: Set(existing.id), name: Set(existing.name), image: Set(existing.image), status: Set("running".to_string()), command: Set(existing.command), cpu_limit: Set(existing.cpu_limit), memory_limit_mb: Set(existing.memory_limit_mb), ports_json: Set(existing.ports_json), env_json: Set(existing.env_json), volumes_json: Set(existing.volumes_json), security_profile: Set(existing.security_profile), pid: Set(rt.pid), restart_policy: Set(existing.restart_policy), created_at: Set(existing.created_at), started_at: Set(Some(now)), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        record_container_event(state.db.clone(), id, "restarted".to_string(), format!("Contenedor reiniciado (PID {})", rt.pid)).await?;
        record_container_log(state.db.clone(), id, "stdout".to_string(), format!("Container {} restarted (PID {})", updated.name, rt.pid)).await?;
        return ok_msg(to_container_dto(updated), "Contenedor reiniciado");
    }

    pub async fn delete_container(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let _ = driver_stop(existing.name.clone());
        Container::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub async fn get_container_runtime(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ContainerRuntimeDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let rt = driver_status(existing.name).map_err(|e| ApiError::internal(e))?;
        return ok(ContainerRuntimeDto { name: rt.name, running: rt.running, pid: rt.pid, cpu_percent: rt.cpu_percent, memory_mb: rt.memory_mb, driver_mode: rt.driver_mode });
    }

    pub async fn get_live_logs(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<Vec<String>> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let lines = driver_read_logs(existing.name, 100).map_err(|e| ApiError::internal(e))?;
        return ok(lines);
    }

    pub async fn exec_in_container(State(ref state): State<AppState>, Path(id): Path<i64>, ValidatedJson(dto): ValidatedJson<ExecCommandDto>) -> ApiResult<ExecOutputDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let res = exec_container_command(existing.name, dto.command.clone()).map_err(|e| ApiError::internal(e))?;
        let code: i64 = res.exit_code.try_into().unwrap_or(-(1));
        return ok(ExecOutputDto { exit_code: code, stdout: res.stdout, stderr: res.stderr });
    }

    pub async fn get_container_logs(State(ref state): State<AppState>, Path(id): Path<i64>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ContainerLogDto>> {
        let _existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let sel = ContainerLog::find().filter(ContainerLogColumn::ContainerId.eq(id)).order_by_desc(ContainerLogColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|l| to_container_log_dto(l)));
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_containers).post(create_container))
            .route("/{id}", get(get_container).patch(update_container).delete(delete_container))
            .route("/{id}/exec", post(exec_in_container))
            .route("/{id}/logs", get(get_container_logs))
            .route("/{id}/logs/live", get(get_live_logs))
            .route("/{id}/restart", post(restart_container))
            .route("/{id}/runtime", get(get_container_runtime))
            .route("/{id}/start", post(start_container))
            .route("/{id}/stop", post(stop_container))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotConfigPayload {
    pub image: String,
    pub command: String,
    pub cpu_limit: f64,
    pub memory_limit_mb: i64,
    pub ports_json: String,
    pub env_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSnapshotDto {
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackDto {
    pub snapshot_id: Option<i64>,
}

fn snap_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

async fn find_target_snapshot(db: Arc<DatabaseConnection>, cid: i64, snap_id: Option<i64>) -> Result<Option<ContainerSnapshotModel>, ApiError> {
    if snap_id.is_some() {
        let one = ContainerSnapshot::find().filter(ContainerSnapshotColumn::Id.eq(snap_id.unwrap())).filter(ContainerSnapshotColumn::ContainerId.eq(cid)).one(db.as_ref()).await?;
        return Ok(one);
    }
    let latest = ContainerSnapshot::find().filter(ContainerSnapshotColumn::ContainerId.eq(cid)).order_by_desc(ContainerSnapshotColumn::Id).one(db.as_ref()).await?;
    return Ok(latest);
}

pub mod snapshot_routes {
    use super::*;

    pub async fn list_snapshots(State(ref state): State<AppState>, Path(id): Path<i64>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ContainerSnapshotDto>> {
        let _existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let sel = ContainerSnapshot::find().filter(ContainerSnapshotColumn::ContainerId.eq(id)).order_by_desc(ContainerSnapshotColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|s| to_container_snapshot_dto(s)));
    }

    pub async fn create_snapshot(State(ref state): State<AppState>, Path(id): Path<i64>, dto: Json<CreateSnapshotDto>) -> ApiCreated<ContainerSnapshotDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let payload = SnapshotConfigPayload { image: existing.image, command: existing.command, cpu_limit: existing.cpu_limit, memory_limit_mb: existing.memory_limit_mb, ports_json: existing.ports_json, env_json: existing.env_json };
        let raw_json = serde_json::to_string(&payload).map_err(|e| ApiError::internal(format!("serialize snapshot: {}", e)))?;
        let now = snap_now_ts();
        let lbl = dto.label.clone().unwrap_or(format!("snap-{}", now));
        let model = ContainerSnapshotActiveModel { container_id: Set(id), label: Set(lbl.clone()), config_json: Set(raw_json), created_at: Set(now.clone()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        let ev = ContainerEventActiveModel { container_id: Set(id), action: Set("snapshot".to_string()), detail: Set(format!("Snapshot '{}' creado", lbl).to_string()), created_at: Set(now), ..Default::default() };
        let _ = ev.insert(state.db.as_ref()).await?;
        return created_msg(to_container_snapshot_dto(saved), "Snapshot creado");
    }

    pub async fn rollback_snapshot(State(ref state): State<AppState>, Path(id): Path<i64>, dto: Json<RollbackDto>) -> ApiResult<ContainerDto> {
        let existing = Container::get_or_404(state.db.as_ref(), id).await?;
        let snap_opt = find_target_snapshot(state.db.clone(), id, dto.snapshot_id).await?;
        if snap_opt.is_none() {
            return Err(ApiError::not_found("No existe snapshot para este contenedor"));
        }
        let snap = snap_opt.unwrap();
        let cfg: SnapshotConfigPayload = serde_json::from_str(&snap.config_json).map_err(|e| ApiError::internal(format!("parse snapshot: {}", e)))?;
        let was_running = existing.status == "running";
        if was_running {
            let _ = driver_stop(existing.name.clone());
            let _ = driver_start(existing.name.clone(), cfg.command.clone(), cfg.cpu_limit, cfg.memory_limit_mb, cfg.env_json.clone()).map_err(|e| ApiError::internal(e))?;
        }
        let now = snap_now_ts();
        let active = ContainerActiveModel { id: Set(existing.id), name: Set(existing.name), image: Set(cfg.image), status: Set(existing.status), command: Set(cfg.command), cpu_limit: Set(cfg.cpu_limit), memory_limit_mb: Set(cfg.memory_limit_mb), ports_json: Set(cfg.ports_json), env_json: Set(cfg.env_json), volumes_json: Set(existing.volumes_json), security_profile: Set(existing.security_profile), pid: Set(existing.pid), restart_policy: Set(existing.restart_policy), created_at: Set(existing.created_at), started_at: Set(existing.started_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        let ev = ContainerEventActiveModel { container_id: Set(id), action: Set("rollback".to_string()), detail: Set(format!("Rollback aplicado desde snapshot '{}'", snap.label).to_string()), created_at: Set(now), ..Default::default() };
        let _ = ev.insert(state.db.as_ref()).await?;
        return ok_msg(to_container_dto(updated), "Rollback completado");
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/{id}/rollback", post(rollback_snapshot))
            .route("/{id}/snapshot", post(create_snapshot))
            .route("/{id}/snapshots", get(list_snapshots))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportImageDto {
    pub tag: String,
    pub archive_path: String,
}

pub struct ImportImageValidator;

impl ImportImageValidator {
    pub fn validate(model: &ImportImageDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for ImportImageDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("tag", &self.tag).not_empty().min_len(2).max_len(180).with_message("El tag de la imagen es obligatorio");
        __validator.rule_for("archive_path", &self.archive_path).not_empty().with_message("La ruta al archivo .tar o .tar.gz es obligatoria");
        __validator.finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullImageDto {
    pub reference: String,
}

pub struct PullImageValidator;

impl PullImageValidator {
    pub fn validate(model: &PullImageDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for PullImageDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("reference", &self.reference).not_empty().min_len(2).max_len(200).with_message("La referencia de imagen OCI es obligatoria (ej. alpine:latest)");
        __validator.finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildDockerfileDto {
    pub tag: String,
    pub dockerfile: String,
    pub context_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadImageQuery {
    pub tag: Option<String>,
    pub filename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HubSearchQuery {
    pub q: Option<String>,
}

pub struct BuildDockerfileValidator;

impl BuildDockerfileValidator {
    pub fn validate(model: &BuildDockerfileDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for BuildDockerfileDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("tag", &self.tag).not_empty().min_len(2).max_len(180).with_message("El tag de destino es obligatorio");
        __validator.rule_for("dockerfile", &self.dockerfile).not_empty().with_message("El contenido del Containerfile es obligatorio");
        __validator.finish()
    }
}

fn image_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

fn extract_first_from_tag(df: String) -> String {
    for line in df.lines() {
        let t = line.trim();
        if t.to_ascii_uppercase().starts_with("FROM ") {
            let first = t.split_whitespace().nth(1).unwrap_or("");
            return first.to_string();
        }
    }
    return "".to_string();
}

pub mod image_routes {
    use super::*;

    pub async fn list_images(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ImageLayerDto>> {
        let all_layers = ImageLayer::find().order_by_desc(ImageLayerColumn::Id).all(state.db.as_ref()).await?;
        let mut seen_tags: Vec<String> = vec![];
        let mut grouped: Vec<ImageLayerDto> = vec![];
        for l in &all_layers {
            if !(seen_tags.contains(&l.tag)) {
                seen_tags.push(l.tag.clone());
                let total_size: i64 = all_layers.iter().filter(|x| x.tag == l.tag).map(|x| x.size_bytes).sum();
                grouped.push(ImageLayerDto { id: l.id, tag: l.tag.clone(), digest: l.digest.clone(), size_bytes: total_size, local_path: l.local_path.clone(), created_at: l.created_at.clone() });
            }
        }
        let total: u64 = grouped.len().try_into().unwrap_or(0);
        return ok(Page::new(grouped, total, q.page.unwrap_or(1), q.per_page.unwrap_or(20)));
    }

    pub async fn import_image(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<ImportImageDto>) -> ApiCreated<ImageLayerDto> {
        let imported = import_oci_archive(dto.tag.clone(), dto.archive_path.clone()).map_err(|e| ApiError::bad_request(e))?;
        let existing = ImageLayer::find().filter(ImageLayerColumn::Digest.eq(imported.digest.clone())).one(state.db.as_ref()).await?;
        if existing.is_some() {
            return created_msg(to_image_layer_dto(existing.unwrap()), "Capa OCI deduplicada (ya en caché)");
        }
        let model = ImageLayerActiveModel { tag: Set(imported.tag), digest: Set(imported.digest), size_bytes: Set(imported.size_bytes), local_path: Set(imported.local_path), created_at: Set(image_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_image_layer_dto(saved), "Imagen OCI importada");
    }

    pub async fn upload_image(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<UploadImageQuery>, body: Bytes) -> ApiCreated<ImageLayerDto> {
        if body.is_empty() {
            return Err(ApiError::bad_request("No se recibió ningún archivo .tar o .tar.gz"));
        }
        let tag_val = q.tag.clone().unwrap_or("uploaded:latest".to_string());
        let file_name = q.filename.clone().unwrap_or("layer.tar.gz".to_string());
        let imported = save_and_import_oci_bytes(tag_val, file_name, body.to_vec()).map_err(|e| ApiError::bad_request(e))?;
        let existing = ImageLayer::find().filter(ImageLayerColumn::Digest.eq(imported.digest.clone())).one(state.db.as_ref()).await?;
        if existing.is_some() {
            return created_msg(to_image_layer_dto(existing.unwrap()), "Capa OCI deduplicada (ya en caché)");
        }
        let model = ImageLayerActiveModel { tag: Set(imported.tag), digest: Set(imported.digest), size_bytes: Set(imported.size_bytes), local_path: Set(imported.local_path), created_at: Set(image_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_image_layer_dto(saved), "Imagen OCI subida e importada");
    }

    pub async fn list_image_configs(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ImageConfigDto>> {
        let sel = ImageConfig::find().order_by_desc(ImageConfigColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|c| to_image_config_dto(c)));
    }

    pub async fn search_hub(axum::extract::Query(q): axum::extract::Query<HubSearchQuery>) -> ApiResult<Vec<HubRepoResult>> {
        let term = q.q.clone().unwrap_or("".to_string());
        let res = hub_search_images(term).map_err(|e| ApiError::bad_request(e))?;
        return ok(res);
    }

    pub async fn scout_image(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ScoutReport> {
        let layer = ImageLayer::get_or_404(state.db.as_ref(), id).await?;
        let report = scout_scan_layer(layer.local_path).map_err(|e| ApiError::internal(e))?;
        return ok(report);
    }

    pub async fn sign_image(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiCreated<ImageSignatureDto> {
        let layer = ImageLayer::get_or_404(state.db.as_ref(), id).await?;
        let kp = signing_generate_keypair();
        let sig = signing_sign_digest(layer.digest.clone(), kp.secret_key_hex).map_err(|e| ApiError::internal(e))?;
        let model = ImageSignatureActiveModel { image_layer_id: Set(id), digest: Set(layer.digest), public_key_hex: Set(kp.public_key_hex), signature_hex: Set(sig), verified: Set(true), created_at: Set(image_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_image_signature_dto(saved), "Imagen firmada con Ed25519");
    }

    pub async fn verify_image(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<bool> {
        let layer = ImageLayer::get_or_404(state.db.as_ref(), id).await?;
        let sig_opt = ImageSignature::find().filter(ImageSignatureColumn::ImageLayerId.eq(id)).order_by_desc(ImageSignatureColumn::Id).one(state.db.as_ref()).await?;
        if sig_opt.is_none() {
            return Err(ApiError::not_found("La imagen no tiene firma Ed25519 registrada"));
        }
        let sig = sig_opt.unwrap();
        let valid = signing_verify_digest(layer.digest, sig.signature_hex, sig.public_key_hex).map_err(|e| ApiError::internal(e))?;
        return ok(valid);
    }

    pub async fn pull_image(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<PullImageDto>) -> ApiCreated<Vec<ImageLayerDto>> {
        let bundle = pull_oci_image_bundle(dto.reference.clone()).map_err(|e| ApiError::bad_request(e))?;
        let now = image_now_ts();
        let existing_cfg = ImageConfig::find().filter(ImageConfigColumn::Tag.eq(dto.reference.clone())).one(state.db.as_ref()).await?;
        if existing_cfg.is_none() {
            let cfg_model = ImageConfigActiveModel { tag: Set(dto.reference.clone()), default_command: Set(bundle.config.default_command), default_env_json: Set(bundle.config.default_env_json), working_dir: Set(bundle.config.working_dir), exposed_ports_json: Set(bundle.config.exposed_ports_json), created_at: Set(now.clone()), ..Default::default() };
            let _ = cfg_model.insert(state.db.as_ref()).await?;
        }
        let mut out: Vec<ImageLayerDto> = vec![];
        for layer in bundle.layers {
            let existing = ImageLayer::find().filter(ImageLayerColumn::Digest.eq(layer.digest.clone())).one(state.db.as_ref()).await?;
            if existing.is_some() {
                out.push(to_image_layer_dto(existing.unwrap()));
            } else {
                let model = ImageLayerActiveModel { tag: Set(layer.tag), digest: Set(layer.digest), size_bytes: Set(layer.size_bytes), local_path: Set(layer.local_path), created_at: Set(now.clone()), ..Default::default() };
                let saved = model.insert(state.db.as_ref()).await?;
                out.push(to_image_layer_dto(saved));
            }
        }
        return created_msg(out, "Imagen OCI y configuración descargadas en paralelo");
    }

    pub async fn build_image(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<BuildDockerfileDto>) -> ApiCreated<ImageLayerDto> {
        let base_tag = extract_first_from_tag(dto.dockerfile.clone());
        let mut base_paths: Vec<String> = vec![];
        if !(base_tag.is_empty()) && base_tag != "scratch" {
            let base_layers = ImageLayer::find().filter(ImageLayerColumn::Tag.eq(base_tag)).order_by_asc(ImageLayerColumn::Id).all(state.db.as_ref()).await?;
            for bl in base_layers {
                base_paths.push(bl.local_path);
            }
        }
        let built = build_dockerfile_image_with_base(dto.tag.clone(), dto.dockerfile.clone(), dto.context_dir.clone(), base_paths).map_err(|e| ApiError::bad_request(e))?;
        let now = image_now_ts();
        let existing_cfg = ImageConfig::find().filter(ImageConfigColumn::Tag.eq(dto.tag.clone())).one(state.db.as_ref()).await?;
        if existing_cfg.is_none() {
            let cfg_model = ImageConfigActiveModel { tag: Set(dto.tag.clone()), default_command: Set(built.config.default_command), default_env_json: Set(built.config.default_env_json), working_dir: Set(built.config.working_dir), exposed_ports_json: Set(built.config.exposed_ports_json), created_at: Set(now.clone()), ..Default::default() };
            let _ = cfg_model.insert(state.db.as_ref()).await?;
        }
        let existing_layer = ImageLayer::find().filter(ImageLayerColumn::Digest.eq(built.layer.digest.clone())).one(state.db.as_ref()).await?;
        if existing_layer.is_some() {
            return created_msg(to_image_layer_dto(existing_layer.unwrap()), "Imagen construida (capa deduplicada)");
        }
        let model = ImageLayerActiveModel { tag: Set(built.layer.tag), digest: Set(built.layer.digest), size_bytes: Set(built.layer.size_bytes), local_path: Set(built.layer.local_path), created_at: Set(now), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_image_layer_dto(saved), "Imagen construida desde Containerfile");
    }

    pub async fn export_image_oci(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<Response, ApiError> {
        let target = ImageLayer::get_or_404(state.db.as_ref(), id).await?;
        let all_layers = ImageLayer::find().filter(ImageLayerColumn::Tag.eq(target.tag.clone())).order_by_asc(ImageLayerColumn::Id).all(state.db.as_ref()).await?;
        let mut paths: Vec<String> = vec![];
        for l in all_layers {
            paths.push(l.local_path);
        }
        let bytes = export_oci_image_bytes(target.tag.clone(), paths).map_err(|e| ApiError::internal(e))?;
        let resp = Response::builder().status(200).header("content-type", "application/x-tar").body(Body::from(bytes)).map_err(|e| ApiError::internal(format!("oci export response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn delete_image(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let _existing = ImageLayer::get_or_404(state.db.as_ref(), id).await?;
        ImageLayer::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_images))
            .route("/build", post(build_image))
            .route("/configs", get(list_image_configs))
            .route("/import", post(import_image))
            .route("/pull", post(pull_image))
            .route("/search", get(search_hub))
            .route("/upload", post(upload_image))
            .route("/{id}", delete(delete_image))
            .route("/{id}/export", get(export_image_oci))
            .route("/{id}/scout", get(scout_image))
            .route("/{id}/sign", post(sign_image))
            .route("/{id}/verify", post(verify_image))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVolumeDto {
    pub name: String,
}

pub struct CreateVolumeValidator;

impl CreateVolumeValidator {
    pub fn validate(model: &CreateVolumeDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for CreateVolumeDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")) && !(n.contains("/")), "Nombre de volumen inválido").with_message("El nombre del volumen debe tener entre 2 y 64 caracteres sin espacios ni '/'");
        __validator.finish()
    }
}

fn vol_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

pub mod volume_routes {
    use super::*;

    pub async fn list_volumes(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<VolumeDto>> {
        let sel = Volume::find().order_by_desc(VolumeColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|v| to_volume_dto(v)));
    }

    pub async fn create_volume(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<CreateVolumeDto>) -> ApiCreated<VolumeDto> {
        let path = volume_create(dto.name.clone()).map_err(|e| ApiError::bad_request(e))?;
        let model = VolumeActiveModel { name: Set(dto.name), mount_path: Set(path), driver: Set("local".to_string()), created_at: Set(vol_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_volume_dto(saved), "Volumen persistente creado");
    }

    pub async fn delete_volume(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let existing = Volume::get_or_404(state.db.as_ref(), id).await?;
        let _ = volume_delete(existing.name);
        Volume::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_volumes).post(create_volume))
            .route("/{id}", delete(delete_volume))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBackupDto {
    pub encrypt: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreBackupPath {
    pub name: String,
    pub backup_id: i64,
}

fn bak_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

fn bak_master_key() -> String {
    return env::var("RUSTICONTAINER_VAULT_KEY").unwrap_or_else(|_| env::var("JWT_SECRET").unwrap_or_else(|_| "rusticontainer-local-vault-key".to_string()));
}

fn bak_key_for(encrypted: bool) -> String {
    if encrypted {
        return bak_master_key();
    }
    return "".to_string();
}

pub mod volume_backup_routes {
    use super::*;

    pub async fn list_volume_backups(State(ref state): State<AppState>, Path(name): Path<String>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<VolumeBackupDto>> {
        let sel = VolumeBackup::find().filter(VolumeBackupColumn::VolumeName.eq(name)).order_by_desc(VolumeBackupColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|b| to_volume_backup_dto(b)));
    }

    pub async fn create_volume_backup(State(ref state): State<AppState>, Path(name): Path<String>, dto: Json<CreateBackupDto>) -> ApiCreated<VolumeBackupDto> {
        let ts = bak_now_ts();
        let key = bak_key_for(dto.encrypt.unwrap_or(true));
        let res = volume_backup_create(name.clone(), key, ts.clone()).map_err(|e| ApiError::bad_request(e))?;
        let model = VolumeBackupActiveModel { volume_name: Set(res.volume_name), archive_path: Set(res.archive_path), size_bytes: Set(res.size_bytes.try_into().unwrap_or(0)), sha256: Set(res.sha256), encrypted: Set(res.encrypted), created_at: Set(ts), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_volume_backup_dto(saved), "Backup de volumen creado");
    }

    pub async fn restore_volume_backup(State(ref state): State<AppState>, Path(params): Path<RestoreBackupPath>) -> ApiResult<VolumeBackupDto> {
        let bak = VolumeBackup::get_or_404(state.db.as_ref(), params.backup_id).await?;
        let key = bak_key_for(bak.encrypted);
        volume_backup_restore(params.name.clone(), bak.archive_path.clone(), key).map_err(|e| ApiError::bad_request(e))?;
        return ok_msg(to_volume_backup_dto(bak), "Volumen restaurado desde backup");
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/{name}/backup", post(create_volume_backup))
            .route("/{name}/backups", get(list_volume_backups))
            .route("/{name}/restore/{backup_id}", post(restore_volume_backup))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSecretDto {
    pub name: String,
    pub value: String,
    pub container_id: Option<i64>,
}

pub struct CreateSecretValidator;

impl CreateSecretValidator {
    pub fn validate(model: &CreateSecretDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for CreateSecretDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")), "El nombre del secreto no puede contener espacios").with_message("El nombre del secreto debe tener entre 2 y 64 caracteres sin espacios");
        __validator.rule_for("value", &self.value).not_empty().with_message("El valor del secreto es obligatorio");
        __validator.finish()
    }
}

fn vault_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

fn vault_master_key() -> String {
    return env::var("RUSTICONTAINER_VAULT_KEY").unwrap_or_else(|_| env::var("JWT_SECRET").unwrap_or_else(|_| "rusticontainer-local-vault-key".to_string()));
}

pub mod vault_routes {
    use super::*;

    pub async fn list_secrets(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<SecretEntryDto>> {
        let sel = SecretEntry::find().order_by_desc(SecretEntryColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|s| to_secret_entry_dto(s)));
    }

    pub async fn create_secret(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<CreateSecretDto>) -> ApiCreated<SecretEntryDto> {
        let pair = vault_encrypt_secret(vault_master_key(), dto.value).map_err(|e| ApiError::internal(e))?;
        let model = SecretEntryActiveModel { name: Set(dto.name), ciphertext_hex: Set(pair.ciphertext_hex), nonce_hex: Set(pair.nonce_hex), container_id: Set(dto.container_id), created_at: Set(vault_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_secret_entry_dto(saved), "Secreto guardado y cifrado en AES-256-GCM");
    }

    pub async fn delete_secret(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let _existing = SecretEntry::get_or_404(state.db.as_ref(), id).await?;
        SecretEntry::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_secrets).post(create_secret))
            .route("/{id}", delete(delete_secret))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackUpDto {
    pub name: String,
    pub yaml_content: String,
}

pub struct StackUpValidator;

impl StackUpValidator {
    pub fn validate(model: &StackUpDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for StackUpDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")), "El nombre del stack no puede contener espacios").with_message("El nombre del stack debe tener entre 2 y 64 caracteres sin espacios");
        __validator.rule_for("yaml_content", &self.yaml_content).not_empty().with_message("El contenido compose.yaml es obligatorio");
        __validator.finish()
    }
}

fn stack_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

pub mod stack_routes {
    use super::*;

    pub async fn list_stacks(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ComposeStackDto>> {
        let sel = ComposeStack::find().order_by_desc(ComposeStackColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|s| to_compose_stack_dto(s)));
    }

    pub async fn stack_up(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<StackUpDto>) -> ApiCreated<ComposeStackDto> {
        let services = parse_compose_services(dto.yaml_content.clone()).map_err(|e| ApiError::bad_request(e))?;
        let now = stack_now_ts();
        let count: i64 = services.len().try_into().unwrap_or(0);
        for svc in services {
            for dep in &svc.depends_on {
                if dep.condition == "service_healthy" {
                    let dep_cname = format!("{}-{}", dto.name, dep.service);
                    let _ = wait_service_healthy(dep_cname, None, 1, 5);
                }
            }
            let cname = format!("{}-{}", dto.name, svc.name);
            let existing = Container::find().filter(ContainerColumn::Name.eq(cname.clone())).one(state.db.as_ref()).await?;
            if existing.is_none() {
                let _ = network_allocate_stack(cname.clone(), dto.name.clone(), svc.name.clone());
                let model = ContainerActiveModel { name: Set(cname.clone()), image: Set(svc.image.clone()), status: Set("running".to_string()), command: Set(svc.command.clone()), cpu_limit: Set(svc.cpu_limit), memory_limit_mb: Set(svc.memory_limit_mb), ports_json: Set(svc.ports_json.clone()), env_json: Set(svc.env_json.clone()), volumes_json: Set(svc.volumes_json.clone()), security_profile: Set("default".to_string()), pid: Set(0), restart_policy: Set("unless-stopped".to_string()), created_at: Set(now.clone()), started_at: Set(Some(now.clone())), ..Default::default() };
                let _ = model.insert(state.db.as_ref()).await?;
                let empty_layers: Vec<String> = vec![];
                let _ = driver_start_prod(cname.clone(), svc.command, svc.cpu_limit, svc.memory_limit_mb, svc.env_json, empty_layers, "default".to_string(), svc.volumes_json, svc.ports_json);
                if svc.healthcheck_cmd.is_some() {
                    let _ = wait_service_healthy(cname, svc.healthcheck_cmd, svc.healthcheck_interval_secs, svc.healthcheck_retries);
                }
            }
        }
        let st_model = ComposeStackActiveModel { name: Set(dto.name), yaml_content: Set(dto.yaml_content), status: Set("running".to_string()), services_count: Set(count), created_at: Set(now), ..Default::default() };
        let saved = st_model.insert(state.db.as_ref()).await?;
        return created_msg(to_compose_stack_dto(saved), "Stack Compose levantado");
    }

    pub async fn stack_down(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<ComposeStackDto> {
        let existing = ComposeStack::get_or_404(state.db.as_ref(), id).await?;
        let prefix = format!("{}-", existing.name);
        let all_c = Container::find().all(state.db.as_ref()).await?;
        for c in all_c {
            if c.name.starts_with(prefix.as_str()) {
                let _ = driver_stop(c.name.clone());
                let active = ContainerActiveModel { id: Set(c.id), name: Set(c.name), image: Set(c.image), status: Set("stopped".to_string()), command: Set(c.command), cpu_limit: Set(c.cpu_limit), memory_limit_mb: Set(c.memory_limit_mb), ports_json: Set(c.ports_json), env_json: Set(c.env_json), volumes_json: Set(c.volumes_json), security_profile: Set(c.security_profile), pid: Set(0), restart_policy: Set(c.restart_policy), created_at: Set(c.created_at), started_at: Set(c.started_at), ..Default::default() };
                let _ = active.update(state.db.as_ref()).await?;
            }
        }
        let st_active = ComposeStackActiveModel { id: Set(existing.id), name: Set(existing.name), yaml_content: Set(existing.yaml_content), status: Set("stopped".to_string()), services_count: Set(existing.services_count), created_at: Set(existing.created_at), ..Default::default() };
        let updated = st_active.update(state.db.as_ref()).await?;
        return ok_msg(to_compose_stack_dto(updated), "Stack Compose detenido");
    }

    pub async fn stack_k8s_export(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<String> {
        let existing = ComposeStack::get_or_404(state.db.as_ref(), id).await?;
        let yaml = export_compose_to_k8s(existing.name, existing.yaml_content).map_err(|e| ApiError::bad_request(e))?;
        return ok(yaml);
    }

    pub async fn delete_stack(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let _existing = ComposeStack::get_or_404(state.db.as_ref(), id).await?;
        ComposeStack::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_stacks))
            .route("/up", post(stack_up))
            .route("/{id}", delete(delete_stack))
            .route("/{id}/down", post(stack_down))
            .route("/{id}/k8s", get(stack_k8s_export))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSandboxDto {
    pub name: String,
    pub agent_type: String,
    pub image: Option<String>,
    pub command: Option<String>,
    pub isolation_mode: Option<String>,
    pub allowed_egress_domains: Option<Vec<String>>,
    pub read_only_rootfs: Option<bool>,
    pub max_pids: Option<i64>,
}

pub struct CreateSandboxValidator;

impl CreateSandboxValidator {
    pub fn validate(model: &CreateSandboxDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for CreateSandboxDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")), "El nombre del sandbox no puede contener espacios").with_message("El nombre debe tener entre 2 y 64 caracteres sin espacios");
        __validator.rule_for("agent_type", &self.agent_type).not_empty().with_message("El tipo de agente es obligatorio (ej. claude-code, codex, custom)");
        __validator.finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSandboxPolicyDto {
    pub allowed_egress_domains: Vec<String>,
    pub read_only_rootfs: bool,
    pub max_pids: i64,
    pub allow_exec: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyPayload {
    pub allowed_egress_domains: Vec<String>,
    pub read_only_rootfs: bool,
    pub max_pids: i64,
    pub allow_exec: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EgressAllowDto {
    pub domain: String,
}

fn sb_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

pub mod sandbox_routes {
    use super::*;

    pub async fn get_capabilities() -> ApiResult<MicroVmCapabilities> {
        return ok(microvm_capabilities());
    }

    pub async fn list_sandboxes(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<AgentSandboxDto>> {
        let sel = AgentSandbox::find().order_by_desc(AgentSandboxColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|s| to_agent_sandbox_dto(s)));
    }

    pub async fn create_sandbox(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<CreateSandboxDto>) -> ApiCreated<AgentSandboxDto> {
        let now = sb_now_ts();
        let img = dto.image.clone().unwrap_or("alpine:latest".to_string());
        let cmd = dto.command.clone().unwrap_or("echo Agent-Sandbox-Ready".to_string());
        let iso = dto.isolation_mode.clone().unwrap_or("container".to_string());
        let cname = format!("sb-{}", dto.name);
        let pol = PolicyPayload { allowed_egress_domains: dto.allowed_egress_domains.clone().unwrap_or(vec![]), read_only_rootfs: dto.read_only_rootfs.unwrap_or(true), max_pids: dto.max_pids.unwrap_or(64), allow_exec: true };
        let pol_json = serde_json::to_string(&pol).map_err(|e| ApiError::internal(format!("serialize policy: {}", e)))?;
        let _ = policy_apply_json(cname.clone(), pol_json.clone()).map_err(|e| ApiError::bad_request(e))?;
        let c_model = ContainerActiveModel { name: Set(cname.clone()), image: Set(img), status: Set("running".to_string()), command: Set(cmd.clone()), cpu_limit: Set(0.5 + 0.5), memory_limit_mb: Set(256), ports_json: Set("[]".to_string()), env_json: Set("{}".to_string()), volumes_json: Set("[]".to_string()), security_profile: Set("default".to_string()), pid: Set(0), restart_policy: Set("unless-stopped".to_string()), created_at: Set(now.clone()), started_at: Set(Some(now.clone())), ..Default::default() };
        let saved_c = c_model.insert(state.db.as_ref()).await?;
        let empty_layers: Vec<String> = vec![];
        let _ = driver_start_full(cname, cmd, 0.5 + 0.5, 256, "{}".to_string(), empty_layers, "default".to_string(), "[]".to_string());
        let sb_model = AgentSandboxActiveModel { name: Set(dto.name), agent_type: Set(dto.agent_type), container_id: Set(saved_c.id), isolation_mode: Set(iso), policy_json: Set(pol_json), status: Set("running".to_string()), created_at: Set(now), ..Default::default() };
        let saved_sb = sb_model.insert(state.db.as_ref()).await?;
        return created_msg(to_agent_sandbox_dto(saved_sb), "Agent Sandbox iniciado");
    }

    pub async fn update_sandbox_policy(State(ref state): State<AppState>, Path(id): Path<i64>, dto: Json<UpdateSandboxPolicyDto>) -> ApiResult<AgentSandboxDto> {
        let existing = AgentSandbox::get_or_404(state.db.as_ref(), id).await?;
        let c = Container::get_or_404(state.db.as_ref(), existing.container_id).await?;
        let pol = PolicyPayload { allowed_egress_domains: dto.allowed_egress_domains.clone(), read_only_rootfs: dto.read_only_rootfs, max_pids: dto.max_pids, allow_exec: dto.allow_exec };
        let pol_json = serde_json::to_string(&pol).map_err(|e| ApiError::internal(format!("serialize policy: {}", e)))?;
        let _ = policy_apply_json(c.name, pol_json.clone()).map_err(|e| ApiError::bad_request(e))?;
        let active = AgentSandboxActiveModel { id: Set(existing.id), name: Set(existing.name), agent_type: Set(existing.agent_type), container_id: Set(existing.container_id), isolation_mode: Set(existing.isolation_mode), policy_json: Set(pol_json), status: Set(existing.status), created_at: Set(existing.created_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        return ok_msg(to_agent_sandbox_dto(updated), "Política de runtime actualizada");
    }

    pub async fn stop_sandbox(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<AgentSandboxDto> {
        let existing = AgentSandbox::get_or_404(state.db.as_ref(), id).await?;
        let c = Container::get_or_404(state.db.as_ref(), existing.container_id).await?;
        let _ = driver_stop(c.name);
        let active = AgentSandboxActiveModel { id: Set(existing.id), name: Set(existing.name), agent_type: Set(existing.agent_type), container_id: Set(existing.container_id), isolation_mode: Set(existing.isolation_mode), policy_json: Set(existing.policy_json), status: Set("stopped".to_string()), created_at: Set(existing.created_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        return ok_msg(to_agent_sandbox_dto(updated), "Agent Sandbox detenido");
    }

    pub async fn get_egress_logs(State(ref state): State<AppState>, Path(id): Path<i64>) -> ApiResult<Vec<EgressAuditRecord>> {
        let existing = AgentSandbox::get_or_404(state.db.as_ref(), id).await?;
        let c = Container::get_or_404(state.db.as_ref(), existing.container_id).await?;
        return ok(policy_egress_events(c.name));
    }

    pub async fn allow_egress_domain_route(State(ref state): State<AppState>, Path(id): Path<i64>, dto: Json<EgressAllowDto>) -> ApiResult<AgentSandboxDto> {
        let existing = AgentSandbox::get_or_404(state.db.as_ref(), id).await?;
        let c = Container::get_or_404(state.db.as_ref(), existing.container_id).await?;
        let pol_json = policy_allow_egress(c.name.clone(), dto.domain.clone());
        let ev = EgressEventActiveModel { sandbox_id: Set(existing.id), container_name: Set(c.name), destination_host: Set(dto.domain.clone()), port: Set(443), action: Set("allowed".to_string()), created_at: Set(sb_now_ts()), ..Default::default() };
        let _ = ev.insert(state.db.as_ref()).await?;
        let active = AgentSandboxActiveModel { id: Set(existing.id), name: Set(existing.name), agent_type: Set(existing.agent_type), container_id: Set(existing.container_id), isolation_mode: Set(existing.isolation_mode), policy_json: Set(pol_json), status: Set(existing.status), created_at: Set(existing.created_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        return ok_msg(to_agent_sandbox_dto(updated), "Dominio añadido a la allowlist egress");
    }

    pub async fn delete_sandbox(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let existing = AgentSandbox::get_or_404(state.db.as_ref(), id).await?;
        let _ = Container::delete_by_id(existing.container_id).exec(state.db.as_ref()).await;
        AgentSandbox::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(list_sandboxes).post(create_sandbox))
            .route("/capabilities", get(get_capabilities))
            .route("/{id}", delete(delete_sandbox))
            .route("/{id}/egress-allow", post(allow_egress_domain_route))
            .route("/{id}/egress-logs", get(get_egress_logs))
            .route("/{id}/policy", post(update_sandbox_policy))
            .route("/{id}/stop", post(stop_sandbox))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProxyRouteDto {
    pub name: String,
    pub path_prefix: Option<String>,
    pub container_id: i64,
    pub target_port: i64,
    pub domain: Option<String>,
    pub tls_enabled: Option<bool>,
    pub auto_wake: Option<bool>,
    pub idle_timeout_secs: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueTlsDto {
    pub domain: Option<String>,
}

pub struct CreateProxyRouteValidator;

impl CreateProxyRouteValidator {
    pub fn validate(model: &CreateProxyRouteDto) -> Result<(), ApiError> {
        model.validate()
    }
}

impl Validatable for CreateProxyRouteDto {
    fn validate(&self) -> Result<(), ApiError> {
        let mut __validator = FluentValidator::new();
        __validator.rule_for("name", &self.name).not_empty().min_len(2).max_len(64).must(|n| !(n.contains(" ")), "El nombre de ruta no puede contener espacios").with_message("El nombre debe tener entre 2 y 64 caracteres sin espacios");
        __validator.finish()
    }
}

fn proxy_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

async fn forward_to_route(db: Arc<DatabaseConnection>, route_name: String, method: String, subpath: String, body: String) -> Result<Response, ApiError> {
    let route_opt = ProxyRoute::find().filter(ProxyRouteColumn::Name.eq(route_name)).filter(ProxyRouteColumn::Enabled.eq(true)).one(db.as_ref()).await?;
    if route_opt.is_none() {
        return Err(ApiError::not_found("Ruta de proxy no encontrada o deshabilitada"));
    }
    let route = route_opt.unwrap();
    let container = Container::get_or_404(db.as_ref(), route.container_id).await?;
    let now = proxy_now_ts();
    if container.status != "running" && route.auto_wake {
        let rt = driver_start(container.name.clone(), container.command.clone(), container.cpu_limit, container.memory_limit_mb, container.env_json.clone()).map_err(|e| ApiError::internal(format!("wake-on-http failed: {}", e)))?;
        let c_active = ContainerActiveModel { id: Set(container.id), name: Set(container.name.clone()), image: Set(container.image), status: Set("running".to_string()), command: Set(container.command), cpu_limit: Set(container.cpu_limit), memory_limit_mb: Set(container.memory_limit_mb), ports_json: Set(container.ports_json), env_json: Set(container.env_json), volumes_json: Set(container.volumes_json), security_profile: Set(container.security_profile), pid: Set(rt.pid), restart_policy: Set(container.restart_policy), created_at: Set(container.created_at), started_at: Set(Some(now.clone())), ..Default::default() };
        let _ = c_active.update(db.as_ref()).await?;
        let _ = rt.pid;
        sleep(Duration::from_millis(250)).await;
    }
    let r_active = ProxyRouteActiveModel { id: Set(route.id), name: Set(route.name.clone()), path_prefix: Set(route.path_prefix.clone()), container_id: Set(route.container_id), target_port: Set(route.target_port), enabled: Set(route.enabled), domain: Set(route.domain.clone()), tls_enabled: Set(route.tls_enabled), tls_mode: Set(route.tls_mode.clone()), auto_wake: Set(route.auto_wake), idle_timeout_secs: Set(route.idle_timeout_secs), last_request_at: Set(Some(now)), created_at: Set(route.created_at.clone()), ..Default::default() };
    let _ = r_active.update(db.as_ref()).await?;
    let host = resolve_container_proxy_host(container.name);
    let upstream = proxy_forward_http(method, host, route.target_port, subpath, body).map_err(|e| ApiError::internal(e))?;
    let resp = Response::builder().status(upstream.status).header("content-type", upstream.content_type).body(Body::from(upstream.body)).map_err(|e| ApiError::internal(format!("proxy response: {}", e)))?;
    return Ok(resp);
}

fn resolve_tls_mode(tls_on: bool) -> String {
    if tls_on {
        return "self-signed".to_string();
    }
    return "none".to_string();
}

pub mod proxy_admin_routes {
    use super::*;

    pub async fn list_proxy_routes(State(ref state): State<AppState>, axum::extract::Query(q): axum::extract::Query<PageQuery>) -> ApiResult<Page<ProxyRouteDto>> {
        let sel = ProxyRoute::find().order_by_desc(ProxyRouteColumn::Id);
        let page = paginate_select(sel, state.db.as_ref(), &q).await?;
        return ok(page.map(|r| to_proxy_route_dto(r)));
    }

    pub async fn create_proxy_route(State(ref state): State<AppState>, ValidatedJson(dto): ValidatedJson<CreateProxyRouteDto>) -> ApiCreated<ProxyRouteDto> {
        if dto.target_port < 1 || dto.target_port > 65535 {
            return Err(ApiError::validation("target_port", "target_port debe estar entre 1 y 65535"));
        }
        let _container = Container::get_or_404(state.db.as_ref(), dto.container_id).await?;
        let prefix = dto.path_prefix.clone().unwrap_or(format!("/proxy/{}", dto.name));
        let tls_on = dto.tls_enabled.unwrap_or(false);
        let tls_mode_val = resolve_tls_mode(tls_on);
        let model = ProxyRouteActiveModel { name: Set(dto.name), path_prefix: Set(prefix), container_id: Set(dto.container_id), target_port: Set(dto.target_port), enabled: Set(true), domain: Set(dto.domain), tls_enabled: Set(tls_on), tls_mode: Set(tls_mode_val), auto_wake: Set(dto.auto_wake.unwrap_or(false)), idle_timeout_secs: Set(dto.idle_timeout_secs.unwrap_or(0)), last_request_at: Set(None), created_at: Set(proxy_now_ts()), ..Default::default() };
        let saved = model.insert(state.db.as_ref()).await?;
        return created_msg(to_proxy_route_dto(saved), "Ruta de Reverse Proxy creada");
    }

    pub async fn enable_route_tls(State(ref state): State<AppState>, Path(id): Path<i64>, dto: Json<IssueTlsDto>) -> ApiResult<ProxyRouteDto> {
        let existing = ProxyRoute::get_or_404(state.db.as_ref(), id).await?;
        let dom = dto.domain.clone().unwrap_or_else(|| existing.domain.clone().unwrap_or(format!("{}.localhost", existing.name)));
        let _cert = proxy_issue_tls_cert(dom.clone()).map_err(|e| ApiError::bad_request(e))?;
        let active = ProxyRouteActiveModel { id: Set(existing.id), name: Set(existing.name), path_prefix: Set(existing.path_prefix), container_id: Set(existing.container_id), target_port: Set(existing.target_port), enabled: Set(existing.enabled), domain: Set(Some(dom)), tls_enabled: Set(true), tls_mode: Set("self-signed".to_string()), auto_wake: Set(existing.auto_wake), idle_timeout_secs: Set(existing.idle_timeout_secs), last_request_at: Set(existing.last_request_at), created_at: Set(existing.created_at), ..Default::default() };
        let updated = active.update(state.db.as_ref()).await?;
        return ok_msg(to_proxy_route_dto(updated), "Certificado TLS emitido y activado");
    }

    pub async fn delete_proxy_route(State(ref state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
        let _existing = ProxyRoute::get_or_404(state.db.as_ref(), id).await?;
        ProxyRoute::delete_by_id(id).exec(state.db.as_ref()).await?;
        return no_content();
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/routes", get(list_proxy_routes).post(create_proxy_route))
            .route("/routes/{id}", delete(delete_proxy_route))
            .route("/routes/{id}/tls", post(enable_route_tls))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySubpathParams {
    pub name: String,
    pub rest: String,
}

pub mod proxy_gateway_routes {
    use super::*;

    pub async fn proxy_root(State(ref state): State<AppState>, Path(name): Path<String>) -> Result<Response, ApiError> {
        return forward_to_route(state.db.clone(), name, "GET".to_string(), "/".to_string(), "".to_string()).await;
    }

    pub async fn proxy_get(State(ref state): State<AppState>, Path(params): Path<ProxySubpathParams>) -> Result<Response, ApiError> {
        return forward_to_route(state.db.clone(), params.name.clone(), "GET".to_string(), params.rest.clone(), "".to_string()).await;
    }

    pub async fn proxy_post(State(ref state): State<AppState>, Path(params): Path<ProxySubpathParams>, body: String) -> Result<Response, ApiError> {
        return forward_to_route(state.db.clone(), params.name.clone(), "POST".to_string(), params.rest.clone(), body).await;
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/{name}", get(proxy_root))
            .route("/{name}/{*rest}", get(proxy_get).post(proxy_post))
    }
}

pub mod acme_challenge_routes {
    use super::*;

    pub async fn serve_acme_token(Path(token): Path<String>) -> Result<Response, ApiError> {
        let key_auth = proxy_get_acme_token(token);
        if key_auth.is_empty() {
            return Err(ApiError::not_found("ACME token no encontrado"));
        }
        let resp = Response::builder().status(200).header("content-type", "text/plain").body(Body::from(key_auth)).map_err(|e| ApiError::internal(format!("acme response: {}", e)))?;
        return Ok(resp);
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/{token}", get(serve_acme_token))
    }
}

fn job_now_ts() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    return format!("{}", secs);
}

async fn healthcheck_and_heal() -> () {
    let _metrics = collect_system_metrics();
}

async fn cleanup_old_logs() -> () {
    let _metrics = collect_system_metrics();
}

async fn run_healthcheck_and_heal(db: Arc<DatabaseConnection>) -> Result<i64, ApiError> {
    let running = Container::find().filter(ContainerColumn::Status.eq("running")).all(db.as_ref()).await?;
    let mut healed_ids: Vec<i64> = vec![];
    for c in running {
        let rt_res = driver_status(c.name.clone());
        let alive = driver_is_pid_alive(c.pid);
        if rt_res.is_ok() {
            let rt = rt_res.unwrap();
            if !(rt.running) && !(alive) {
                if c.restart_policy == "always" || c.restart_policy == "unless-stopped" {
                    let img_layers = ImageLayer::find().filter(ImageLayerColumn::Tag.eq(c.image.clone())).order_by_asc(ImageLayerColumn::Id).all(db.as_ref()).await?;
                    let mut layer_paths: Vec<String> = vec![];
                    for l in img_layers {
                        layer_paths.push(l.local_path);
                    }
                    let restarted = driver_start_prod(c.name.clone(), c.command.clone(), c.cpu_limit, c.memory_limit_mb, c.env_json.clone(), layer_paths, c.security_profile.clone(), c.volumes_json.clone(), c.ports_json.clone());
                    if restarted.is_ok() {
                        let info = restarted.unwrap();
                        let now = job_now_ts();
                        let cid = c.id;
                        let cname = c.name.clone();
                        let active = ContainerActiveModel { id: Set(c.id), name: Set(c.name), image: Set(c.image), status: Set("running".to_string()), command: Set(c.command), cpu_limit: Set(c.cpu_limit), memory_limit_mb: Set(c.memory_limit_mb), ports_json: Set(c.ports_json), env_json: Set(c.env_json), volumes_json: Set(c.volumes_json), security_profile: Set(c.security_profile), pid: Set(info.pid), restart_policy: Set(c.restart_policy), created_at: Set(c.created_at), started_at: Set(Some(now.clone())), ..Default::default() };
                        let _ = active.update(db.as_ref()).await?;
                        let ev = ContainerEventActiveModel { container_id: Set(cid), action: Set("auto-healed".to_string()), detail: Set(format!("Auto-healing reinició {} (PID {})", cname, info.pid).to_string()), created_at: Set(now.clone()), ..Default::default() };
                        let _ = ev.insert(db.as_ref()).await?;
                        let log = ContainerLogActiveModel { container_id: Set(cid), stream: Set("stdout".to_string()), message: Set(format!("[auto-heal] restarted {} (PID {})", cname, info.pid).to_string()), created_at: Set(now), ..Default::default() };
                        let _ = log.insert(db.as_ref()).await?;
                        healed_ids.push(cid);
                    }
                } else {
                    let active = ContainerActiveModel { id: Set(c.id), name: Set(c.name), image: Set(c.image), status: Set("exited".to_string()), command: Set(c.command), cpu_limit: Set(c.cpu_limit), memory_limit_mb: Set(c.memory_limit_mb), ports_json: Set(c.ports_json), env_json: Set(c.env_json), volumes_json: Set(c.volumes_json), security_profile: Set(c.security_profile), pid: Set(0), restart_policy: Set(c.restart_policy), created_at: Set(c.created_at), started_at: Set(c.started_at), ..Default::default() };
                    let _ = active.update(db.as_ref()).await?;
                }
            }
        }
    }
    return Ok(healed_ids.len().try_into().unwrap_or(0));
}

async fn run_cleanup_old_logs(db: Arc<DatabaseConnection>) -> Result<(), ApiError> {
    let logs = ContainerLog::find().order_by_desc(ContainerLogColumn::Id).all(db.as_ref()).await?;
    if logs.len() > 2000 {
        let cutoff = logs[1999].id;
        let _ = ContainerLog::delete_many().filter(ContainerLogColumn::Id.lt(cutoff)).exec(db.as_ref()).await?;
    }
    return Ok(());
}

async fn run_auto_hibernate(db: Arc<DatabaseConnection>) -> Result<i64, ApiError> {
    let now_secs: i64 = job_now_ts().parse().unwrap_or(0);
    let routes = ProxyRoute::find().filter(ProxyRouteColumn::AutoWake.eq(true)).all(db.as_ref()).await?;
    let mut hibernated_ids: Vec<i64> = vec![];
    for r in routes {
        if r.idle_timeout_secs > 0 && r.last_request_at.is_some() {
            let last_secs: i64 = r.last_request_at.unwrap_or("0".to_string()).parse().unwrap_or(0);
            if now_secs.saturating_sub(last_secs) >= r.idle_timeout_secs {
                let c_opt = Container::find_by_id(r.container_id).one(db.as_ref()).await?;
                if c_opt.is_some() {
                    let c = c_opt.unwrap();
                    if c.status == "running" {
                        let cid = c.id;
                        let _ = driver_stop(c.name.clone());
                        let active = ContainerActiveModel { id: Set(c.id), name: Set(c.name), image: Set(c.image), status: Set("hibernating".to_string()), command: Set(c.command), cpu_limit: Set(c.cpu_limit), memory_limit_mb: Set(c.memory_limit_mb), ports_json: Set(c.ports_json), env_json: Set(c.env_json), volumes_json: Set(c.volumes_json), security_profile: Set(c.security_profile), pid: Set(0), restart_policy: Set(c.restart_policy), created_at: Set(c.created_at), started_at: Set(c.started_at), ..Default::default() };
                        let _ = active.update(db.as_ref()).await?;
                        hibernated_ids.push(cid);
                    }
                }
            }
        }
    }
    return Ok(hibernated_ids.len().try_into().unwrap_or(0));
}

pub mod system_routes {
    use super::*;

    pub async fn get_system_stats(State(ref state): State<AppState>) -> ApiResult<SystemStatsDto> {
        let m = collect_system_metrics();
        let all_containers = Container::find().all(state.db.as_ref()).await?;
        let total = all_containers.len().try_into().unwrap_or(0);
        let running = all_containers.iter().filter(|c| c.status == "running").count().try_into().unwrap_or(0);
        let stopped = total - running;
        return ok(SystemStatsDto { cpu_usage_percent: m.cpu_usage_percent, memory_used_mb: m.memory_used_mb, memory_total_mb: m.memory_total_mb, disk_used_gb: m.disk_used_gb, disk_total_gb: m.disk_total_gb, os_name: m.os_name, driver_mode: m.driver_mode, containers_total: total, containers_running: running, containers_stopped: stopped });
    }

    pub async fn trigger_heal_and_cleanup(State(ref state): State<AppState>) -> ApiResult<i64> {
        let healed = run_healthcheck_and_heal(state.db.clone()).await?;
        let _ = run_cleanup_old_logs(state.db.clone()).await?;
        return ok_msg(healed, "Auto-healing y limpieza ejecutados");
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/heal", post(trigger_heal_and_cleanup))
            .route("/stats", get(get_system_stats))
    }
}

fn status_to_gauge(st: String) -> i64 {
    if st == "running" {
        return 1;
    }
    return 0;
}

pub mod prometheus_routes {
    use super::*;

    pub async fn get_prometheus_metrics(State(ref state): State<AppState>) -> Result<Response, ApiError> {
        let m = collect_system_metrics();
        let all_containers = Container::find().all(state.db.as_ref()).await?;
        let total = all_containers.len();
        let running = all_containers.iter().filter(|c| c.status == "running").count();
        let mut body = format!("# HELP rusticontainer_containers_total Total registered containers\n# TYPE rusticontainer_containers_total gauge\nrusticontainer_containers_total {}\n# HELP rusticontainer_containers_running Running containers\n# TYPE rusticontainer_containers_running gauge\nrusticontainer_containers_running {}\n# HELP rusticontainer_system_cpu_percent Host CPU usage percent\n# TYPE rusticontainer_system_cpu_percent gauge\nrusticontainer_system_cpu_percent {}\n# HELP rusticontainer_system_memory_used_bytes Host memory used in bytes\n# TYPE rusticontainer_system_memory_used_bytes gauge\nrusticontainer_system_memory_used_bytes {}\n# TYPE rusticontainer_container_running gauge\n# TYPE rusticontainer_container_cpu_percent gauge\n# TYPE rusticontainer_container_memory_bytes gauge\n# TYPE rusticontainer_container_pid gauge\n", total, running, m.cpu_usage_percent, m.memory_used_mb * 1024 * 1024);
        for c in all_containers {
            let line = prometheus_container_line(c.name.clone(), c.image.clone(), c.status == "running", c.pid);
            body.push_str(line.as_str());
        }
        let resp = Response::builder().status(200).header("content-type", "text/plain; version=0.0.4; charset=utf-8").body(Body::from(body)).map_err(|e| ApiError::internal(format!("metrics response: {}", e)))?;
        return Ok(resp);
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_prometheus_metrics))
    }
}

pub mod network_routes {
    use super::*;

    pub async fn list_network_hosts() -> ApiResult<Vec<NetworkLease>> {
        return ok(network_list_hosts());
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/hosts", get(list_network_hosts))
    }
}

pub mod ui_routes {
    use super::*;

    pub async fn ui_index() -> Result<Html<String>, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada (ejecuta con ENABLE_UI=true o --ui)"));
        }
        return Ok(Html(ui_index_html()));
    }

    pub async fn ui_styles() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "text/css; charset=utf-8").body(Body::from(ui_styles_css())).map_err(|e| ApiError::internal(format!("ui response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn ui_script() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "application/javascript; charset=utf-8").body(Body::from(ui_app_js())).map_err(|e| ApiError::internal(format!("ui response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn ui_i18n_script() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "application/javascript; charset=utf-8").body(Body::from(ui_i18n_js())).map_err(|e| ApiError::internal(format!("ui response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn ui_logo() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "image/png").body(Body::from(ui_logo_png())).map_err(|e| ApiError::internal(format!("ui logo response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn ui_logo_light() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "image/png").body(Body::from(ui_logo_light_png())).map_err(|e| ApiError::internal(format!("ui logo-light response: {}", e)))?;
        return Ok(resp);
    }

    pub async fn ui_logo_dark() -> Result<Response, ApiError> {
        if !(is_ui_enabled()) {
            return Err(ApiError::not_found("UI web deshabilitada"));
        }
        let resp = Response::builder().status(200).header("content-type", "image/png").body(Body::from(ui_logo_dark_png())).map_err(|e| ApiError::internal(format!("ui logo-dark response: {}", e)))?;
        return Ok(resp);
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(ui_index))
            .route("/app.js", get(ui_script))
            .route("/i18n.js", get(ui_i18n_script))
            .route("/logo-dark.png", get(ui_logo_dark))
            .route("/logo-light.png", get(ui_logo_light))
            .route("/logo.png", get(ui_logo))
            .route("/styles.css", get(ui_styles))
    }
}

#[cfg(test)]
mod flowrust_tests {
    use super::*;

    #[tokio::test]
    async fn test_createcontainerdto_asigna_campos_correctamente() {
        let dto = CreateContainerDto { name: "api-edge".to_string(), image: "alpine:latest".to_string(), command: Some("sleep 30".to_string()), cpu_limit: Some(0.5), memory_limit_mb: Some(128), ports_json: None, env_json: None, volumes_json: None, security_profile: None, network_mode: None, restart_policy: None };
        assert_eq!(dto.name, "api-edge");
        assert_eq!(dto.image, "alpine:latest");
    }

    #[tokio::test]
    async fn test_createcontainervalidator_rechaza_nombre_vac_o_o_con_espacios() {
        let bad = CreateContainerDto { name: "bad name".to_string(), image: "alpine:latest".to_string(), command: None, cpu_limit: None, memory_limit_mb: None, ports_json: None, env_json: None, volumes_json: None, security_profile: None, network_mode: None, restart_policy: None };
        let res = CreateContainerValidator::validate(&bad);
        assert!(res.is_err());
    }

    #[tokio::test]
    async fn test_importimagevalidator_rechaza_campos_vac_os() {
        let bad = ImportImageDto { tag: "".to_string(), archive_path: "".to_string() };
        let res = ImportImageValidator::validate(&bad);
        assert!(res.is_err());
    }

    #[tokio::test]
    async fn test_snapshotconfigpayload_serializa_y_deserializa_correctamente() {
        let payload = SnapshotConfigPayload { image: "alpine:latest".to_string(), command: "sleep 10".to_string(), cpu_limit: 0.5, memory_limit_mb: 128, ports_json: "[]".to_string(), env_json: "{}".to_string() };
        let json = serde_json::to_string(&payload).unwrap();
        let parsed: SnapshotConfigPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.image, "alpine:latest");
        assert_eq!(parsed.memory_limit_mb, 128);
    }

    #[tokio::test]
    async fn test_assets_ui_embebidos_est_n_presentes() {
        assert!(ui_index_html().contains("RustiContainer"));
        assert!(ui_app_js().contains("/api/v1/system/stats"));
    }

    #[tokio::test]
    async fn test_updatecontainervalidator_rechaza_memoria_menor_a_16_mib() {
        let bad = UpdateContainerDto { command: None, cpu_limit: Some(0.5), memory_limit_mb: Some(4), ports_json: None, env_json: None, volumes_json: None, security_profile: None, network_mode: None, restart_policy: None };
        let res = UpdateContainerValidator::validate(&bad);
        assert!(res.is_err());
    }

    #[tokio::test]
    async fn test_status_filter_cond_construye_condici_n_sin_fallar() {
        let _all = status_filter_cond(None);
        let _running = status_filter_cond(Some("running".to_string()));
        assert!(true);
    }

    #[tokio::test]
    async fn test_pullimagevalidator_y_createproxyroutevalidator_rechazan_vac_os() {
        let bad_pull = PullImageDto { reference: "".to_string() };
        assert!(PullImageValidator::validate(&bad_pull).is_err());
        let bad_proxy = CreateProxyRouteDto { name: "bad route".to_string(), path_prefix: None, container_id: 1, target_port: 8080, domain: None, tls_enabled: None, auto_wake: None, idle_timeout_secs: None };
        assert!(CreateProxyRouteValidator::validate(&bad_proxy).is_err());
        let bad_vol = CreateVolumeDto { name: "bad/vol".to_string() };
        assert!(CreateVolumeValidator::validate(&bad_vol).is_err());
        let bad_stack = StackUpDto { name: "bad stack".to_string(), yaml_content: "".to_string() };
        assert!(StackUpValidator::validate(&bad_stack).is_err());
        let bad_sb = CreateSandboxDto { name: "bad sb".to_string(), agent_type: "".to_string(), image: None, command: None, isolation_mode: None, allowed_egress_domains: None, read_only_rootfs: None, max_pids: None };
        assert!(CreateSandboxValidator::validate(&bad_sb).is_err());
    }

}

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<DatabaseConnection>,
    pub mediator: Arc<Mediator>,
    pub jwt: JwtConfig,
    pub jobs: DatabaseJobStore,
}

impl AsRef<JwtConfig> for AppState {
    fn as_ref(&self) -> &JwtConfig { &self.jwt }
}


pub async fn migrate_entities(db: &DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    let backend = db.get_database_backend();
    let schema = sea_orm::Schema::new(backend);
    let mut stmt_container = schema.create_table_from_entity(container::Entity);
    stmt_container.if_not_exists();
    db.execute(backend.build(&stmt_container)).await?;
    let mut stmt_image_layer = schema.create_table_from_entity(image_layer::Entity);
    stmt_image_layer.if_not_exists();
    db.execute(backend.build(&stmt_image_layer)).await?;
    let mut stmt_image_config = schema.create_table_from_entity(image_config::Entity);
    stmt_image_config.if_not_exists();
    db.execute(backend.build(&stmt_image_config)).await?;
    let mut stmt_container_log = schema.create_table_from_entity(container_log::Entity);
    stmt_container_log.if_not_exists();
    db.execute(backend.build(&stmt_container_log)).await?;
    let mut stmt_container_event = schema.create_table_from_entity(container_event::Entity);
    stmt_container_event.if_not_exists();
    db.execute(backend.build(&stmt_container_event)).await?;
    let mut stmt_container_snapshot = schema.create_table_from_entity(container_snapshot::Entity);
    stmt_container_snapshot.if_not_exists();
    db.execute(backend.build(&stmt_container_snapshot)).await?;
    let mut stmt_proxy_route = schema.create_table_from_entity(proxy_route::Entity);
    stmt_proxy_route.if_not_exists();
    db.execute(backend.build(&stmt_proxy_route)).await?;
    let mut stmt_volume = schema.create_table_from_entity(volume::Entity);
    stmt_volume.if_not_exists();
    db.execute(backend.build(&stmt_volume)).await?;
    let mut stmt_compose_stack = schema.create_table_from_entity(compose_stack::Entity);
    stmt_compose_stack.if_not_exists();
    db.execute(backend.build(&stmt_compose_stack)).await?;
    let mut stmt_image_signature = schema.create_table_from_entity(image_signature::Entity);
    stmt_image_signature.if_not_exists();
    db.execute(backend.build(&stmt_image_signature)).await?;
    let mut stmt_agent_sandbox = schema.create_table_from_entity(agent_sandbox::Entity);
    stmt_agent_sandbox.if_not_exists();
    db.execute(backend.build(&stmt_agent_sandbox)).await?;
    let mut stmt_secret_entry = schema.create_table_from_entity(secret_entry::Entity);
    stmt_secret_entry.if_not_exists();
    db.execute(backend.build(&stmt_secret_entry)).await?;
    let mut stmt_volume_backup = schema.create_table_from_entity(volume_backup::Entity);
    stmt_volume_backup.if_not_exists();
    db.execute(backend.build(&stmt_volume_backup)).await?;
    let mut stmt_egress_event = schema.create_table_from_entity(egress_event::Entity);
    stmt_egress_event.if_not_exists();
    db.execute(backend.build(&stmt_egress_event)).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = AppConfig::from_env_or_dev();
    let mut db_opts = sea_orm::ConnectOptions::new(&cfg.database_url);
    if cfg.database_url == "sqlite::memory:" {
        db_opts.max_connections(1);
    }
    let db = Arc::new(Database::connect(db_opts).await?);
    migrate_entities(&db).await?;
    let mut mediator = Mediator::new();
    let jobs = DatabaseJobStore::new(Arc::clone(&db));
    jobs.ensure_table().await?;
    let state = AppState { db: Arc::clone(&db), mediator: Arc::new(mediator), jwt: JwtConfig::new(cfg.jwt_secret.clone(), cfg.jwt_ttl_seconds), jobs };
    if std::env::args().any(|a| a == "--seed") {
        println!("No se encontraron funciones @seeder en el proyecto.");
        return Ok(());
    }
    flowrust_runtime::cron::spawn_cron_task("healthcheck_and_heal", "*/1 * * * *", || async move { let _ = healthcheck_and_heal().await; });
    flowrust_runtime::cron::spawn_cron_task("cleanup_old_logs", "0 * * * *", || async move { let _ = cleanup_old_logs().await; });
    let limiter = RateLimiter::new(cfg.rate_limit_max, cfg.rate_limit_window_secs);

pub const OPENAPI_SPEC_JSON: &str = "{\n  \"openapi\": \"3.1.0\",\n  \"info\": {\n    \"title\": \"FlowRust API\",\n    \"version\": \"0.1.0\"\n  },\n  \"paths\": {\n    \"/.well-known/acme-challenge/{token}\": {\n      \"get\": {\n        \"operationId\": \"serve_acme_token\",\n        \"tags\": [\"AcmeChallenge\"],\n        \"parameters\": [{ \"name\": \"token\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"string\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers\": {\n      \"get\": {\n        \"operationId\": \"list_containers\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"$ref\": \"#/components/schemas/u64\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"$ref\": \"#/components/schemas/u64\" } }, { \"name\": \"status\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"string\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"create_container\",\n        \"tags\": [\"Containers\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateContainerDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}\": {\n      \"get\": {\n        \"operationId\": \"get_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"patch\": {\n        \"operationId\": \"update_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/UpdateContainerDto\" } } }\n        },\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"delete\": {\n        \"operationId\": \"delete_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/exec\": {\n      \"post\": {\n        \"operationId\": \"exec_in_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ExecCommandDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/logs\": {\n      \"get\": {\n        \"operationId\": \"get_container_logs\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/logs/live\": {\n      \"get\": {\n        \"operationId\": \"get_live_logs\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/restart\": {\n      \"post\": {\n        \"operationId\": \"restart_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/rollback\": {\n      \"post\": {\n        \"operationId\": \"rollback_snapshot\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/RollbackDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/runtime\": {\n      \"get\": {\n        \"operationId\": \"get_container_runtime\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/snapshot\": {\n      \"post\": {\n        \"operationId\": \"create_snapshot\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateSnapshotDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/snapshots\": {\n      \"get\": {\n        \"operationId\": \"list_snapshots\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/start\": {\n      \"post\": {\n        \"operationId\": \"start_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/containers/{id}/stop\": {\n      \"post\": {\n        \"operationId\": \"stop_container\",\n        \"tags\": [\"Containers\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images\": {\n      \"get\": {\n        \"operationId\": \"list_images\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/build\": {\n      \"post\": {\n        \"operationId\": \"build_image\",\n        \"tags\": [\"Images\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/BuildDockerfileDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/configs\": {\n      \"get\": {\n        \"operationId\": \"list_image_configs\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/import\": {\n      \"post\": {\n        \"operationId\": \"import_image\",\n        \"tags\": [\"Images\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ImportImageDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/pull\": {\n      \"post\": {\n        \"operationId\": \"pull_image\",\n        \"tags\": [\"Images\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/PullImageDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/search\": {\n      \"get\": {\n        \"operationId\": \"search_hub\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"q\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"string\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/upload\": {\n      \"post\": {\n        \"operationId\": \"upload_image\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"tag\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"string\" } }, { \"name\": \"filename\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"string\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_image\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/{id}/export\": {\n      \"get\": {\n        \"operationId\": \"export_image_oci\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/{id}/scout\": {\n      \"get\": {\n        \"operationId\": \"scout_image\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/{id}/sign\": {\n      \"post\": {\n        \"operationId\": \"sign_image\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/images/{id}/verify\": {\n      \"post\": {\n        \"operationId\": \"verify_image\",\n        \"tags\": [\"Images\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/network/hosts\": {\n      \"get\": {\n        \"operationId\": \"list_network_hosts\",\n        \"tags\": [\"Network\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/proxy/routes\": {\n      \"get\": {\n        \"operationId\": \"list_proxy_routes\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"create_proxy_route\",\n        \"tags\": [\"Proxy\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateProxyRouteDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/proxy/routes/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_proxy_route\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/proxy/routes/{id}/tls\": {\n      \"post\": {\n        \"operationId\": \"enable_route_tls\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/IssueTlsDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes\": {\n      \"get\": {\n        \"operationId\": \"list_sandboxes\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"create_sandbox\",\n        \"tags\": [\"Sandboxes\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateSandboxDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/capabilities\": {\n      \"get\": {\n        \"operationId\": \"get_capabilities\",\n        \"tags\": [\"Sandboxes\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_sandbox\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/{id}/egress-allow\": {\n      \"post\": {\n        \"operationId\": \"allow_egress_domain_route\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/EgressAllowDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/{id}/egress-logs\": {\n      \"get\": {\n        \"operationId\": \"get_egress_logs\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/{id}/policy\": {\n      \"post\": {\n        \"operationId\": \"update_sandbox_policy\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/UpdateSandboxPolicyDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/sandboxes/{id}/stop\": {\n      \"post\": {\n        \"operationId\": \"stop_sandbox\",\n        \"tags\": [\"Sandboxes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/secrets\": {\n      \"get\": {\n        \"operationId\": \"list_secrets\",\n        \"tags\": [\"Secrets\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"create_secret\",\n        \"tags\": [\"Secrets\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateSecretDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/secrets/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_secret\",\n        \"tags\": [\"Secrets\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/stacks\": {\n      \"get\": {\n        \"operationId\": \"list_stacks\",\n        \"tags\": [\"Stacks\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/stacks/up\": {\n      \"post\": {\n        \"operationId\": \"stack_up\",\n        \"tags\": [\"Stacks\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/StackUpDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/stacks/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_stack\",\n        \"tags\": [\"Stacks\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/stacks/{id}/down\": {\n      \"post\": {\n        \"operationId\": \"stack_down\",\n        \"tags\": [\"Stacks\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/stacks/{id}/k8s\": {\n      \"get\": {\n        \"operationId\": \"stack_k8s_export\",\n        \"tags\": [\"Stacks\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/system/heal\": {\n      \"post\": {\n        \"operationId\": \"trigger_heal_and_cleanup\",\n        \"tags\": [\"System\"],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/system/stats\": {\n      \"get\": {\n        \"operationId\": \"get_system_stats\",\n        \"tags\": [\"System\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/volumes\": {\n      \"get\": {\n        \"operationId\": \"list_volumes\",\n        \"tags\": [\"Volumes\"],\n        \"parameters\": [{ \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"create_volume\",\n        \"tags\": [\"Volumes\"],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateVolumeDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"422\": { \"description\": \"Validation Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/volumes/{id}\": {\n      \"delete\": {\n        \"operationId\": \"delete_volume\",\n        \"tags\": [\"Volumes\"],\n        \"parameters\": [{ \"name\": \"id\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"204\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/volumes/{name}/backup\": {\n      \"post\": {\n        \"operationId\": \"create_volume_backup\",\n        \"tags\": [\"Volumes\"],\n        \"parameters\": [{ \"name\": \"name\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"string\" } }],\n        \"requestBody\": {\n          \"required\": true,\n          \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/CreateBackupDto\" } } }\n        },\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/volumes/{name}/backups\": {\n      \"get\": {\n        \"operationId\": \"list_volume_backups\",\n        \"tags\": [\"Volumes\"],\n        \"parameters\": [{ \"name\": \"name\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"string\" } }, { \"name\": \"page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }, { \"name\": \"per_page\", \"in\": \"query\", \"required\": false, \"schema\": { \"type\": \"integer\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/api/v1/volumes/{name}/restore/{backup_id}\": {\n      \"post\": {\n        \"operationId\": \"restore_volume_backup\",\n        \"tags\": [\"Volumes\"],\n        \"parameters\": [{ \"name\": \"params\", \"in\": \"path\", \"required\": true, \"schema\": { \"$ref\": \"#/components/schemas/RestoreBackupPath\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/metrics\": {\n      \"get\": {\n        \"operationId\": \"get_prometheus_metrics\",\n        \"tags\": [\"Metrics\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/proxy/{name}\": {\n      \"get\": {\n        \"operationId\": \"proxy_root\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"name\", \"in\": \"path\", \"required\": true, \"schema\": { \"type\": \"string\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/proxy/{name}/{*rest}\": {\n      \"get\": {\n        \"operationId\": \"proxy_get\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"params\", \"in\": \"path\", \"required\": true, \"schema\": { \"$ref\": \"#/components/schemas/ProxySubpathParams\" } }],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      },\n      \"post\": {\n        \"operationId\": \"proxy_post\",\n        \"tags\": [\"Proxy\"],\n        \"parameters\": [{ \"name\": \"params\", \"in\": \"path\", \"required\": true, \"schema\": { \"$ref\": \"#/components/schemas/ProxySubpathParams\" } }],\n        \"responses\": {\n          \"201\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui\": {\n      \"get\": {\n        \"operationId\": \"ui_index\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/app.js\": {\n      \"get\": {\n        \"operationId\": \"ui_script\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/i18n.js\": {\n      \"get\": {\n        \"operationId\": \"ui_i18n_script\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/logo-dark.png\": {\n      \"get\": {\n        \"operationId\": \"ui_logo_dark\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/logo-light.png\": {\n      \"get\": {\n        \"operationId\": \"ui_logo_light\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/logo.png\": {\n      \"get\": {\n        \"operationId\": \"ui_logo\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    },\n    \"/ui/styles.css\": {\n      \"get\": {\n        \"operationId\": \"ui_styles\",\n        \"tags\": [\"Ui\"],\n        \"responses\": {\n          \"200\": { \"description\": \"Success\" },\n          \"500\": { \"description\": \"Internal Error\", \"content\": { \"application/json\": { \"schema\": { \"$ref\": \"#/components/schemas/ApiError\" } } } }\n        }\n      }\n    }\n  },\n  \"components\": {\n    \"securitySchemes\": {\n      \"bearerAuth\": {\n        \"type\": \"http\",\n        \"scheme\": \"bearer\",\n        \"bearerFormat\": \"JWT\"\n      }\n    },\n    \"schemas\": {\n    \"ContainerDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"image\": { \"type\": \"string\" },\n        \"status\": { \"type\": \"string\" },\n        \"command\": { \"type\": \"string\" },\n        \"cpu_limit\": { \"type\": \"number\" },\n        \"memory_limit_mb\": { \"type\": \"integer\" },\n        \"ports_json\": { \"type\": \"string\" },\n        \"env_json\": { \"type\": \"string\" },\n        \"volumes_json\": { \"type\": \"string\" },\n        \"security_profile\": { \"type\": \"string\" },\n        \"pid\": { \"type\": \"integer\" },\n        \"restart_policy\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" },\n        \"started_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"image\", \"status\", \"command\", \"cpu_limit\", \"memory_limit_mb\", \"ports_json\", \"env_json\", \"volumes_json\", \"security_profile\", \"pid\", \"restart_policy\", \"created_at\"]\n    },\n    \"ContainerLogDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"stream\": { \"type\": \"string\" },\n        \"message\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"container_id\", \"stream\", \"message\", \"created_at\"]\n    },\n    \"ContainerEventDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"action\": { \"type\": \"string\" },\n        \"detail\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"container_id\", \"action\", \"detail\", \"created_at\"]\n    },\n    \"ImageLayerDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"tag\": { \"type\": \"string\" },\n        \"digest\": { \"type\": \"string\" },\n        \"size_bytes\": { \"type\": \"integer\" },\n        \"local_path\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"tag\", \"digest\", \"size_bytes\", \"local_path\", \"created_at\"]\n    },\n    \"ImageConfigDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"tag\": { \"type\": \"string\" },\n        \"default_command\": { \"type\": \"string\" },\n        \"default_env_json\": { \"type\": \"string\" },\n        \"working_dir\": { \"type\": \"string\" },\n        \"exposed_ports_json\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"tag\", \"default_command\", \"default_env_json\", \"working_dir\", \"exposed_ports_json\", \"created_at\"]\n    },\n    \"ContainerRuntimeDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"running\": { \"type\": \"boolean\" },\n        \"pid\": { \"type\": \"integer\" },\n        \"cpu_percent\": { \"type\": \"number\" },\n        \"memory_mb\": { \"type\": \"number\" },\n        \"driver_mode\": { \"type\": \"string\" }\n      },\n      \"required\": [\"name\", \"running\", \"pid\", \"cpu_percent\", \"memory_mb\", \"driver_mode\"]\n    },\n    \"ContainerSnapshotDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"label\": { \"type\": \"string\" },\n        \"config_json\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"container_id\", \"label\", \"config_json\", \"created_at\"]\n    },\n    \"ProxyRouteDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"path_prefix\": { \"type\": \"string\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"target_port\": { \"type\": \"integer\" },\n        \"enabled\": { \"type\": \"boolean\" },\n        \"domain\": { \"type\": \"string\" },\n        \"tls_enabled\": { \"type\": \"boolean\" },\n        \"tls_mode\": { \"type\": \"string\" },\n        \"auto_wake\": { \"type\": \"boolean\" },\n        \"idle_timeout_secs\": { \"type\": \"integer\" },\n        \"last_request_at\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"path_prefix\", \"container_id\", \"target_port\", \"enabled\", \"tls_enabled\", \"tls_mode\", \"auto_wake\", \"idle_timeout_secs\", \"created_at\"]\n    },\n    \"SecretEntryDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"created_at\"]\n    },\n    \"VolumeBackupDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"volume_name\": { \"type\": \"string\" },\n        \"archive_path\": { \"type\": \"string\" },\n        \"size_bytes\": { \"type\": \"integer\" },\n        \"sha256\": { \"type\": \"string\" },\n        \"encrypted\": { \"type\": \"boolean\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"volume_name\", \"archive_path\", \"size_bytes\", \"sha256\", \"encrypted\", \"created_at\"]\n    },\n    \"EgressEventDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"sandbox_id\": { \"type\": \"integer\" },\n        \"container_name\": { \"type\": \"string\" },\n        \"destination_host\": { \"type\": \"string\" },\n        \"port\": { \"type\": \"integer\" },\n        \"action\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"sandbox_id\", \"container_name\", \"destination_host\", \"port\", \"action\", \"created_at\"]\n    },\n    \"VolumeDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"mount_path\": { \"type\": \"string\" },\n        \"driver\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"mount_path\", \"driver\", \"created_at\"]\n    },\n    \"ComposeStackDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"yaml_content\": { \"type\": \"string\" },\n        \"status\": { \"type\": \"string\" },\n        \"services_count\": { \"type\": \"integer\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"yaml_content\", \"status\", \"services_count\", \"created_at\"]\n    },\n    \"ExecOutputDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"exit_code\": { \"type\": \"integer\" },\n        \"stdout\": { \"type\": \"string\" },\n        \"stderr\": { \"type\": \"string\" }\n      },\n      \"required\": [\"exit_code\", \"stdout\", \"stderr\"]\n    },\n    \"ImageSignatureDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"image_layer_id\": { \"type\": \"integer\" },\n        \"digest\": { \"type\": \"string\" },\n        \"public_key_hex\": { \"type\": \"string\" },\n        \"signature_hex\": { \"type\": \"string\" },\n        \"verified\": { \"type\": \"boolean\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"image_layer_id\", \"digest\", \"public_key_hex\", \"signature_hex\", \"verified\", \"created_at\"]\n    },\n    \"AgentSandboxDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"id\": { \"type\": \"integer\" },\n        \"name\": { \"type\": \"string\" },\n        \"agent_type\": { \"type\": \"string\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"isolation_mode\": { \"type\": \"string\" },\n        \"policy_json\": { \"type\": \"string\" },\n        \"status\": { \"type\": \"string\" },\n        \"created_at\": { \"type\": \"string\" }\n      },\n      \"required\": [\"id\", \"name\", \"agent_type\", \"container_id\", \"isolation_mode\", \"policy_json\", \"status\", \"created_at\"]\n    },\n    \"SystemStatsDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"cpu_usage_percent\": { \"type\": \"number\" },\n        \"memory_used_mb\": { \"type\": \"integer\" },\n        \"memory_total_mb\": { \"type\": \"integer\" },\n        \"disk_used_gb\": { \"type\": \"number\" },\n        \"disk_total_gb\": { \"type\": \"number\" },\n        \"os_name\": { \"type\": \"string\" },\n        \"driver_mode\": { \"type\": \"string\" },\n        \"containers_total\": { \"type\": \"integer\" },\n        \"containers_running\": { \"type\": \"integer\" },\n        \"containers_stopped\": { \"type\": \"integer\" }\n      },\n      \"required\": [\"cpu_usage_percent\", \"memory_used_mb\", \"memory_total_mb\", \"disk_used_gb\", \"disk_total_gb\", \"os_name\", \"driver_mode\", \"containers_total\", \"containers_running\", \"containers_stopped\"]\n    },\n    \"CreateContainerDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"image\": { \"type\": \"string\" },\n        \"command\": { \"type\": \"string\" },\n        \"cpu_limit\": { \"type\": \"number\" },\n        \"memory_limit_mb\": { \"type\": \"integer\" },\n        \"ports_json\": { \"type\": \"string\" },\n        \"env_json\": { \"type\": \"string\" },\n        \"volumes_json\": { \"type\": \"string\" },\n        \"security_profile\": { \"type\": \"string\" },\n        \"network_mode\": { \"type\": \"string\" },\n        \"restart_policy\": { \"type\": \"string\" }\n      },\n      \"required\": [\"name\", \"image\"]\n    },\n    \"UpdateContainerDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"command\": { \"type\": \"string\" },\n        \"cpu_limit\": { \"type\": \"number\" },\n        \"memory_limit_mb\": { \"type\": \"integer\" },\n        \"ports_json\": { \"type\": \"string\" },\n        \"env_json\": { \"type\": \"string\" },\n        \"volumes_json\": { \"type\": \"string\" },\n        \"security_profile\": { \"type\": \"string\" },\n        \"network_mode\": { \"type\": \"string\" },\n        \"restart_policy\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"ContainerListQuery\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"page\": { \"$ref\": \"#/components/schemas/u64\" },\n        \"per_page\": { \"$ref\": \"#/components/schemas/u64\" },\n        \"status\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"ExecCommandDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"command\": { \"type\": \"string\" }\n      },\n      \"required\": [\"command\"]\n    },\n    \"SnapshotConfigPayload\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"image\": { \"type\": \"string\" },\n        \"command\": { \"type\": \"string\" },\n        \"cpu_limit\": { \"type\": \"number\" },\n        \"memory_limit_mb\": { \"type\": \"integer\" },\n        \"ports_json\": { \"type\": \"string\" },\n        \"env_json\": { \"type\": \"string\" }\n      },\n      \"required\": [\"image\", \"command\", \"cpu_limit\", \"memory_limit_mb\", \"ports_json\", \"env_json\"]\n    },\n    \"CreateSnapshotDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"label\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"RollbackDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"snapshot_id\": { \"type\": \"integer\" }\n      },\n      \"required\": []\n    },\n    \"ImportImageDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"tag\": { \"type\": \"string\" },\n        \"archive_path\": { \"type\": \"string\" }\n      },\n      \"required\": [\"tag\", \"archive_path\"]\n    },\n    \"PullImageDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"reference\": { \"type\": \"string\" }\n      },\n      \"required\": [\"reference\"]\n    },\n    \"BuildDockerfileDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"tag\": { \"type\": \"string\" },\n        \"dockerfile\": { \"type\": \"string\" },\n        \"context_dir\": { \"type\": \"string\" }\n      },\n      \"required\": [\"tag\", \"dockerfile\"]\n    },\n    \"UploadImageQuery\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"tag\": { \"type\": \"string\" },\n        \"filename\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"HubSearchQuery\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"q\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"CreateVolumeDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" }\n      },\n      \"required\": [\"name\"]\n    },\n    \"CreateBackupDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"encrypt\": { \"type\": \"boolean\" }\n      },\n      \"required\": []\n    },\n    \"RestoreBackupPath\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"backup_id\": { \"type\": \"integer\" }\n      },\n      \"required\": [\"name\", \"backup_id\"]\n    },\n    \"CreateSecretDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"value\": { \"type\": \"string\" },\n        \"container_id\": { \"type\": \"integer\" }\n      },\n      \"required\": [\"name\", \"value\"]\n    },\n    \"StackUpDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"yaml_content\": { \"type\": \"string\" }\n      },\n      \"required\": [\"name\", \"yaml_content\"]\n    },\n    \"CreateSandboxDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"agent_type\": { \"type\": \"string\" },\n        \"image\": { \"type\": \"string\" },\n        \"command\": { \"type\": \"string\" },\n        \"isolation_mode\": { \"type\": \"string\" },\n        \"allowed_egress_domains\": { \"type\": \"array\", \"items\": { \"type\": \"string\" } },\n        \"read_only_rootfs\": { \"type\": \"boolean\" },\n        \"max_pids\": { \"type\": \"integer\" }\n      },\n      \"required\": [\"name\", \"agent_type\"]\n    },\n    \"UpdateSandboxPolicyDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"allowed_egress_domains\": { \"type\": \"array\", \"items\": { \"type\": \"string\" } },\n        \"read_only_rootfs\": { \"type\": \"boolean\" },\n        \"max_pids\": { \"type\": \"integer\" },\n        \"allow_exec\": { \"type\": \"boolean\" }\n      },\n      \"required\": [\"allowed_egress_domains\", \"read_only_rootfs\", \"max_pids\", \"allow_exec\"]\n    },\n    \"PolicyPayload\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"allowed_egress_domains\": { \"type\": \"array\", \"items\": { \"type\": \"string\" } },\n        \"read_only_rootfs\": { \"type\": \"boolean\" },\n        \"max_pids\": { \"type\": \"integer\" },\n        \"allow_exec\": { \"type\": \"boolean\" }\n      },\n      \"required\": [\"allowed_egress_domains\", \"read_only_rootfs\", \"max_pids\", \"allow_exec\"]\n    },\n    \"EgressAllowDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"domain\": { \"type\": \"string\" }\n      },\n      \"required\": [\"domain\"]\n    },\n    \"CreateProxyRouteDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"path_prefix\": { \"type\": \"string\" },\n        \"container_id\": { \"type\": \"integer\" },\n        \"target_port\": { \"type\": \"integer\" },\n        \"domain\": { \"type\": \"string\" },\n        \"tls_enabled\": { \"type\": \"boolean\" },\n        \"auto_wake\": { \"type\": \"boolean\" },\n        \"idle_timeout_secs\": { \"type\": \"integer\" }\n      },\n      \"required\": [\"name\", \"container_id\", \"target_port\"]\n    },\n    \"IssueTlsDto\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"domain\": { \"type\": \"string\" }\n      },\n      \"required\": []\n    },\n    \"ProxySubpathParams\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"name\": { \"type\": \"string\" },\n        \"rest\": { \"type\": \"string\" }\n      },\n      \"required\": [\"name\", \"rest\"]\n    },\n    \"ApiError\": {\n      \"type\": \"object\",\n      \"properties\": {\n        \"success\": { \"type\": \"boolean\" },\n        \"codigo\": { \"type\": \"string\" },\n        \"message\": { \"type\": \"string\" },\n        \"mensaje\": { \"type\": \"string\" },\n        \"detalles\": { \"type\": \"object\" }\n      },\n      \"required\": [\"success\", \"codigo\", \"message\", \"mensaje\"]\n    }\n    }\n  }\n}";
    let app = Router::new()
        .route("/.well-known/acme-challenge/{token}", get(acme_challenge_routes::serve_acme_token))
        .route("/api/v1/containers", get(container_routes::list_containers).post(container_routes::create_container))
        .route("/api/v1/containers/{id}", get(container_routes::get_container).patch(container_routes::update_container).delete(container_routes::delete_container))
        .route("/api/v1/containers/{id}/exec", post(container_routes::exec_in_container))
        .route("/api/v1/containers/{id}/logs", get(container_routes::get_container_logs))
        .route("/api/v1/containers/{id}/logs/live", get(container_routes::get_live_logs))
        .route("/api/v1/containers/{id}/restart", post(container_routes::restart_container))
        .route("/api/v1/containers/{id}/rollback", post(snapshot_routes::rollback_snapshot))
        .route("/api/v1/containers/{id}/runtime", get(container_routes::get_container_runtime))
        .route("/api/v1/containers/{id}/snapshot", post(snapshot_routes::create_snapshot))
        .route("/api/v1/containers/{id}/snapshots", get(snapshot_routes::list_snapshots))
        .route("/api/v1/containers/{id}/start", post(container_routes::start_container))
        .route("/api/v1/containers/{id}/stop", post(container_routes::stop_container))
        .route("/api/v1/images", get(image_routes::list_images))
        .route("/api/v1/images/build", post(image_routes::build_image))
        .route("/api/v1/images/configs", get(image_routes::list_image_configs))
        .route("/api/v1/images/import", post(image_routes::import_image))
        .route("/api/v1/images/pull", post(image_routes::pull_image))
        .route("/api/v1/images/search", get(image_routes::search_hub))
        .route("/api/v1/images/upload", post(image_routes::upload_image))
        .route("/api/v1/images/{id}", delete(image_routes::delete_image))
        .route("/api/v1/images/{id}/export", get(image_routes::export_image_oci))
        .route("/api/v1/images/{id}/scout", get(image_routes::scout_image))
        .route("/api/v1/images/{id}/sign", post(image_routes::sign_image))
        .route("/api/v1/images/{id}/verify", post(image_routes::verify_image))
        .route("/api/v1/network/hosts", get(network_routes::list_network_hosts))
        .route("/api/v1/proxy/routes", get(proxy_admin_routes::list_proxy_routes).post(proxy_admin_routes::create_proxy_route))
        .route("/api/v1/proxy/routes/{id}", delete(proxy_admin_routes::delete_proxy_route))
        .route("/api/v1/proxy/routes/{id}/tls", post(proxy_admin_routes::enable_route_tls))
        .route("/api/v1/sandboxes", get(sandbox_routes::list_sandboxes).post(sandbox_routes::create_sandbox))
        .route("/api/v1/sandboxes/capabilities", get(sandbox_routes::get_capabilities))
        .route("/api/v1/sandboxes/{id}", delete(sandbox_routes::delete_sandbox))
        .route("/api/v1/sandboxes/{id}/egress-allow", post(sandbox_routes::allow_egress_domain_route))
        .route("/api/v1/sandboxes/{id}/egress-logs", get(sandbox_routes::get_egress_logs))
        .route("/api/v1/sandboxes/{id}/policy", post(sandbox_routes::update_sandbox_policy))
        .route("/api/v1/sandboxes/{id}/stop", post(sandbox_routes::stop_sandbox))
        .route("/api/v1/secrets", get(vault_routes::list_secrets).post(vault_routes::create_secret))
        .route("/api/v1/secrets/{id}", delete(vault_routes::delete_secret))
        .route("/api/v1/stacks", get(stack_routes::list_stacks))
        .route("/api/v1/stacks/up", post(stack_routes::stack_up))
        .route("/api/v1/stacks/{id}", delete(stack_routes::delete_stack))
        .route("/api/v1/stacks/{id}/down", post(stack_routes::stack_down))
        .route("/api/v1/stacks/{id}/k8s", get(stack_routes::stack_k8s_export))
        .route("/api/v1/system/heal", post(system_routes::trigger_heal_and_cleanup))
        .route("/api/v1/system/stats", get(system_routes::get_system_stats))
        .route("/api/v1/volumes", get(volume_routes::list_volumes).post(volume_routes::create_volume))
        .route("/api/v1/volumes/{id}", delete(volume_routes::delete_volume))
        .route("/api/v1/volumes/{name}/backup", post(volume_backup_routes::create_volume_backup))
        .route("/api/v1/volumes/{name}/backups", get(volume_backup_routes::list_volume_backups))
        .route("/api/v1/volumes/{name}/restore/{backup_id}", post(volume_backup_routes::restore_volume_backup))
        .route("/metrics", get(prometheus_routes::get_prometheus_metrics))
        .route("/proxy/{name}", get(proxy_gateway_routes::proxy_root))
        .route("/proxy/{name}/{*rest}", get(proxy_gateway_routes::proxy_get).post(proxy_gateway_routes::proxy_post))
        .route("/ui", get(ui_routes::ui_index))
        .route("/ui/app.js", get(ui_routes::ui_script))
        .route("/ui/i18n.js", get(ui_routes::ui_i18n_script))
        .route("/ui/logo-dark.png", get(ui_routes::ui_logo_dark))
        .route("/ui/logo-light.png", get(ui_routes::ui_logo_light))
        .route("/ui/logo.png", get(ui_routes::ui_logo))
        .route("/ui/styles.css", get(ui_routes::ui_styles))
        .merge(health_router(Arc::clone(&db)))
        .merge(openapi_router(OPENAPI_SPEC_JSON))
        .layer(build_cors_layer(&cfg.cors_origins))
        .layer(axum::middleware::from_fn_with_state(limiter, rate_limit_middleware))
        .layer(axum::middleware::from_fn(request_logging_middleware))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(&cfg.server_addr).await?;
    println!("FlowRust app escuchando en http://{}", cfg.server_addr);
    axum::serve(listener, app).await?;
    Ok(())
}
