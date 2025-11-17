//! gRPC API接口

use serde::{Deserialize, Serialize};

/// gRPC服务定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrpcService {
    pub name: String,
    pub version: String,
}

impl GrpcService {
    pub fn new(name: String, version: String) -> Self {
        Self { name, version }
    }
}
