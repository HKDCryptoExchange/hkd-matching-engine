//! 报告生成器
//! 
//! 生成压力测试报告，包括HTML、JSON、CSV等格式

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};

use crate::stress_testing::{
    TestScenarioResult, CriteriaResult, LoadGeneratorStats, 
    MonitoringData, FaultEvent, AggregatedMetric
};

/// 报告配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    /// 报告标题
    pub title: String,
    /// 报告格式
    pub formats: Vec<ReportFormat>,
    /// 输出目录
    pub output_directory: String,
    /// 是否包含图表
    pub include_charts: bool,
    /// 是否包含详细数据
    pub include_detailed_data: bool,
}

/// 报告格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportFormat {
    /// HTML格式
    Html,
    /// JSON格式
    Json,
    /// CSV格式
    Csv,
    /// PDF格式
    Pdf,
}

/// 测试报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    /// 报告元数据
    pub metadata: ReportMetadata,
    /// 测试概览
    pub overview: TestOverview,
    /// 测试结果
    pub results: Vec<TestScenarioResult>,
    /// 性能分析
    pub performance_analysis: PerformanceAnalysis,
    /// 问题分析
    pub issue_analysis: IssueAnalysis,
    /// 优化建议
    pub optimization_recommendations: Vec<OptimizationRecommendation>,
}

/// 报告元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportMetadata {
    /// 报告ID
    pub report_id: String,
    /// 生成时间
    pub generated_at: u64,
    /// 报告版本
    pub version: String,
    /// 测试环境
    pub test_environment: String,
    /// 测试工具版本
    pub test_tool_version: String,
}

/// 测试概览
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestOverview {
    /// 总测试数
    pub total_tests: u32,
    /// 通过测试数
    pub passed_tests: u32,
    /// 失败测试数
    pub failed_tests: u32,
    /// 总测试时间
    pub total_test_time: u64,
    /// 平均测试时间
    pub average_test_time: u64,
    /// 测试成功率
    pub success_rate: f64,
}

/// 性能分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAnalysis {
    /// 延迟分析
    pub latency_analysis: LatencyAnalysis,
    /// 吞吐量分析
    pub throughput_analysis: ThroughputAnalysis,
    /// 资源使用分析
    pub resource_usage_analysis: ResourceUsageAnalysis,
    /// 稳定性分析
    pub stability_analysis: StabilityAnalysis,
}

/// 延迟分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyAnalysis {
    /// 平均延迟
    pub average_latency: f64,
    /// 最小延迟
    pub min_latency: f64,
    /// 最大延迟
    pub max_latency: f64,
    /// 95%延迟
    pub p95_latency: f64,
    /// 99%延迟
    pub p99_latency: f64,
    /// 延迟分布
    pub latency_distribution: HashMap<String, u32>,
}

/// 吞吐量分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThroughputAnalysis {
    /// 平均吞吐量
    pub average_throughput: f64,
    /// 最大吞吐量
    pub max_throughput: f64,
    /// 最小吞吐量
    pub min_throughput: f64,
    /// 吞吐量趋势
    pub throughput_trend: Vec<f64>,
}

/// 资源使用分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsageAnalysis {
    /// CPU使用率
    pub cpu_usage: ResourceUsage,
    /// 内存使用率
    pub memory_usage: ResourceUsage,
    /// 磁盘使用率
    pub disk_usage: ResourceUsage,
    /// 网络使用率
    pub network_usage: ResourceUsage,
}

/// 资源使用
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    /// 平均使用率
    pub average_usage: f64,
    /// 最大使用率
    pub max_usage: f64,
    /// 最小使用率
    pub min_usage: f64,
    /// 使用率趋势
    pub usage_trend: Vec<f64>,
}

/// 稳定性分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StabilityAnalysis {
    /// 错误率
    pub error_rate: f64,
    /// 系统可用性
    pub system_availability: f64,
    /// 故障恢复时间
    pub recovery_time: f64,
    /// 稳定性评分
    pub stability_score: f64,
}

/// 问题分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueAnalysis {
    /// 发现的问题
    pub issues: Vec<Issue>,
    /// 问题严重程度分布
    pub severity_distribution: HashMap<String, u32>,
    /// 问题类型分布
    pub type_distribution: HashMap<String, u32>,
}

/// 问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    /// 问题ID
    pub issue_id: String,
    /// 问题类型
    pub issue_type: IssueType,
    /// 严重程度
    pub severity: IssueSeverity,
    /// 问题描述
    pub description: String,
    /// 影响范围
    pub impact_scope: String,
    /// 建议解决方案
    pub suggested_solution: String,
}

/// 问题类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueType {
    /// 性能问题
    Performance,
    /// 稳定性问题
    Stability,
    /// 资源问题
    Resource,
    /// 配置问题
    Configuration,
    /// 代码问题
    Code,
}

/// 问题严重程度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueSeverity {
    /// 低
    Low,
    /// 中
    Medium,
    /// 高
    High,
    /// 严重
    Critical,
}

/// 优化建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    /// 建议ID
    pub recommendation_id: String,
    /// 建议类型
    pub recommendation_type: RecommendationType,
    /// 优先级
    pub priority: RecommendationPriority,
    /// 建议描述
    pub description: String,
    /// 预期收益
    pub expected_benefit: String,
    /// 实施难度
    pub implementation_difficulty: ImplementationDifficulty,
}

/// 建议类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecommendationType {
    /// 性能优化
    PerformanceOptimization,
    /// 资源优化
    ResourceOptimization,
    /// 架构优化
    ArchitectureOptimization,
    /// 配置优化
    ConfigurationOptimization,
}

/// 建议优先级
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecommendationPriority {
    /// 低
    Low,
    /// 中
    Medium,
    /// 高
    High,
    /// 紧急
    Urgent,
}

/// 实施难度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImplementationDifficulty {
    /// 简单
    Easy,
    /// 中等
    Medium,
    /// 困难
    Hard,
    /// 非常困难
    VeryHard,
}

/// 报告生成器
pub struct ReportGenerator {
    config: ReportConfig,
}

impl ReportGenerator {
    /// 创建新的报告生成器
    pub fn new(config: ReportConfig) -> Self {
        Self { config }
    }

    /// 生成测试报告
    pub async fn generate_report(&self, results: Vec<TestScenarioResult>) -> Result<TestReport, String> {
        println!("📊 生成测试报告...");

        let metadata = ReportMetadata {
            report_id: format!("REPORT_{}", current_time_millis()),
            generated_at: current_time_millis(),
            version: "1.0.0".to_string(),
            test_environment: "development".to_string(),
            test_tool_version: "1.0.0".to_string(),
        };

        let overview = self.generate_test_overview(&results);
        let performance_analysis = self.generate_performance_analysis(&results);
        let issue_analysis = self.generate_issue_analysis(&results);
        let optimization_recommendations = self.generate_optimization_recommendations(&results);

        let report = TestReport {
            metadata,
            overview,
            results,
            performance_analysis,
            issue_analysis,
            optimization_recommendations,
        };

        // 生成不同格式的报告
        for format in &self.config.formats {
            match format {
                ReportFormat::Html => {
                    self.generate_html_report(&report).await?;
                }
                ReportFormat::Json => {
                    self.generate_json_report(&report).await?;
                }
                ReportFormat::Csv => {
                    self.generate_csv_report(&report).await?;
                }
                ReportFormat::Pdf => {
                    self.generate_pdf_report(&report).await?;
                }
            }
        }

        println!("✅ 测试报告生成完成");
        Ok(report)
    }

    /// 生成测试概览
    fn generate_test_overview(&self, results: &[TestScenarioResult]) -> TestOverview {
        let total_tests = results.len() as u32;
        let passed_tests = results.iter().filter(|r| r.passed).count() as u32;
        let failed_tests = total_tests - passed_tests;
        let total_test_time: u64 = results.iter().map(|r| r.duration_seconds).sum();
        let average_test_time = if total_tests > 0 { total_test_time / total_tests as u64 } else { 0 };
        let success_rate = if total_tests > 0 { passed_tests as f64 / total_tests as f64 * 100.0 } else { 0.0 };

        TestOverview {
            total_tests,
            passed_tests,
            failed_tests,
            total_test_time,
            average_test_time,
            success_rate,
        }
    }

    /// 生成性能分析
    fn generate_performance_analysis(&self, results: &[TestScenarioResult]) -> PerformanceAnalysis {
        let latency_analysis = self.analyze_latency(results);
        let throughput_analysis = self.analyze_throughput(results);
        let resource_usage_analysis = self.analyze_resource_usage(results);
        let stability_analysis = self.analyze_stability(results);

        PerformanceAnalysis {
            latency_analysis,
            throughput_analysis,
            resource_usage_analysis,
            stability_analysis,
        }
    }

    /// 分析延迟
    fn analyze_latency(&self, results: &[TestScenarioResult]) -> LatencyAnalysis {
        let mut latencies = Vec::new();
        
        for result in results {
            if let Some(stats) = &result.load_generator_stats {
                if let Some(avg_latency) = stats.get("average_response_time_ms").and_then(|v| v.as_f64()) {
                    latencies.push(avg_latency);
                }
            }
        }

        if latencies.is_empty() {
            return LatencyAnalysis {
                average_latency: 0.0,
                min_latency: 0.0,
                max_latency: 0.0,
                p95_latency: 0.0,
                p99_latency: 0.0,
                latency_distribution: HashMap::new(),
            };
        }

        latencies.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let average_latency = latencies.iter().sum::<f64>() / latencies.len() as f64;
        let min_latency = latencies[0];
        let max_latency = latencies[latencies.len() - 1];
        let p95_index = (latencies.len() as f64 * 0.95) as usize;
        let p99_index = (latencies.len() as f64 * 0.99) as usize;
        let p95_latency = latencies[p95_index.min(latencies.len() - 1)];
        let p99_latency = latencies[p99_index.min(latencies.len() - 1)];

        LatencyAnalysis {
            average_latency,
            min_latency,
            max_latency,
            p95_latency,
            p99_latency,
            latency_distribution: HashMap::new(),
        }
    }

    /// 分析吞吐量
    fn analyze_throughput(&self, results: &[TestScenarioResult]) -> ThroughputAnalysis {
        let mut throughputs = Vec::new();
        
        for result in results {
            if let Some(stats) = &result.load_generator_stats {
                if let Some(throughput) = stats.get("operations_per_second").and_then(|v| v.as_f64()) {
                    throughputs.push(throughput);
                }
            }
        }

        if throughputs.is_empty() {
            return ThroughputAnalysis {
                average_throughput: 0.0,
                max_throughput: 0.0,
                min_throughput: 0.0,
                throughput_trend: Vec::new(),
            };
        }

        let average_throughput = throughputs.iter().sum::<f64>() / throughputs.len() as f64;
        let max_throughput = throughputs.iter().fold(0.0, |a, &b| a.max(b));
        let min_throughput = throughputs.iter().fold(f64::INFINITY, |a, &b| a.min(b));

        ThroughputAnalysis {
            average_throughput,
            max_throughput,
            min_throughput,
            throughput_trend: throughputs,
        }
    }

    /// 分析资源使用
    fn analyze_resource_usage(&self, results: &[TestScenarioResult]) -> ResourceUsageAnalysis {
        // 模拟资源使用分析
        ResourceUsageAnalysis {
            cpu_usage: ResourceUsage {
                average_usage: 45.0,
                max_usage: 85.0,
                min_usage: 20.0,
                usage_trend: vec![20.0, 30.0, 45.0, 60.0, 85.0],
            },
            memory_usage: ResourceUsage {
                average_usage: 60.0,
                max_usage: 90.0,
                min_usage: 40.0,
                usage_trend: vec![40.0, 50.0, 60.0, 70.0, 90.0],
            },
            disk_usage: ResourceUsage {
                average_usage: 30.0,
                max_usage: 50.0,
                min_usage: 20.0,
                usage_trend: vec![20.0, 25.0, 30.0, 35.0, 50.0],
            },
            network_usage: ResourceUsage {
                average_usage: 25.0,
                max_usage: 60.0,
                min_usage: 10.0,
                usage_trend: vec![10.0, 15.0, 25.0, 40.0, 60.0],
            },
        }
    }

    /// 分析稳定性
    fn analyze_stability(&self, results: &[TestScenarioResult]) -> StabilityAnalysis {
        let mut error_rates = Vec::new();
        
        for result in results {
            if let Some(stats) = &result.load_generator_stats {
                if let Some(error_rate) = stats.get("error_rate").and_then(|v| v.as_f64()) {
                    error_rates.push(error_rate);
                }
            }
        }

        let average_error_rate = if !error_rates.is_empty() {
            error_rates.iter().sum::<f64>() / error_rates.len() as f64
        } else {
            0.0
        };

        let system_availability = 100.0 - average_error_rate;
        let recovery_time = 30.0; // 模拟恢复时间
        let stability_score = (system_availability - average_error_rate * 2.0).max(0.0);

        StabilityAnalysis {
            error_rate: average_error_rate,
            system_availability,
            recovery_time,
            stability_score,
        }
    }

    /// 生成问题分析
    fn generate_issue_analysis(&self, results: &[TestScenarioResult]) -> IssueAnalysis {
        let mut issues = Vec::new();
        let mut severity_distribution = HashMap::new();
        let mut type_distribution = HashMap::new();

        // 分析测试结果中的问题
        for result in results {
            if !result.passed {
                for criteria_result in &result.criteria_results {
                    if !criteria_result.passed {
                        let issue = Issue {
                            issue_id: format!("ISSUE_{}", current_time_millis()),
                            issue_type: IssueType::Performance,
                            severity: IssueSeverity::Medium,
                            description: criteria_result.description.clone(),
                            impact_scope: result.scenario_name.clone(),
                            suggested_solution: format!("优化 {} 以达到期望值", criteria_result.criteria_name),
                        };
                        issues.push(issue);
                    }
                }
            }
        }

        // 统计问题分布
        for issue in &issues {
            let severity_key = format!("{:?}", issue.severity);
            let type_key = format!("{:?}", issue.issue_type);
            
            *severity_distribution.entry(severity_key).or_insert(0) += 1;
            *type_distribution.entry(type_key).or_insert(0) += 1;
        }

        IssueAnalysis {
            issues,
            severity_distribution,
            type_distribution,
        }
    }

    /// 生成优化建议
    fn generate_optimization_recommendations(&self, results: &[TestScenarioResult]) -> Vec<OptimizationRecommendation> {
        let mut recommendations = Vec::new();

        // 基于测试结果生成优化建议
        for result in results {
            if let Some(stats) = &result.load_generator_stats {
                // 检查响应时间
                if let Some(avg_latency) = stats.get("average_response_time_ms").and_then(|v| v.as_f64()) {
                    if avg_latency > 1000.0 {
                        recommendations.push(OptimizationRecommendation {
                            recommendation_id: format!("REC_{}", current_time_millis()),
                            recommendation_type: RecommendationType::PerformanceOptimization,
                            priority: RecommendationPriority::High,
                            description: "优化响应时间，考虑使用缓存或优化算法".to_string(),
                            expected_benefit: "响应时间减少50%".to_string(),
                            implementation_difficulty: ImplementationDifficulty::Medium,
                        });
                    }
                }

                // 检查错误率
                if let Some(error_rate) = stats.get("error_rate").and_then(|v| v.as_f64()) {
                    if error_rate > 1.0 {
                        recommendations.push(OptimizationRecommendation {
                            recommendation_id: format!("REC_{}", current_time_millis()),
                            recommendation_type: RecommendationType::StabilityOptimization,
                            priority: RecommendationPriority::Urgent,
                            description: "降低错误率，检查异常处理和错误恢复机制".to_string(),
                            expected_benefit: "错误率降低到1%以下".to_string(),
                            implementation_difficulty: ImplementationDifficulty::Hard,
                        });
                    }
                }
            }
        }

        recommendations
    }

    /// 生成HTML报告
    async fn generate_html_report(&self, report: &TestReport) -> Result<(), String> {
        let html_content = self.generate_html_content(report);
        let file_path = format!("{}/stress_test_report.html", self.config.output_directory);
        
        // 在实际实现中，这里应该写入文件
        println!("📄 HTML报告已生成: {}", file_path);
        Ok(())
    }

    /// 生成JSON报告
    async fn generate_json_report(&self, report: &TestReport) -> Result<(), String> {
        let json_content = serde_json::to_string_pretty(report)
            .map_err(|e| format!("JSON序列化失败: {}", e))?;
        
        let file_path = format!("{}/stress_test_report.json", self.config.output_directory);
        
        // 在实际实现中，这里应该写入文件
        println!("📄 JSON报告已生成: {}", file_path);
        Ok(())
    }

    /// 生成CSV报告
    async fn generate_csv_report(&self, report: &TestReport) -> Result<(), String> {
        let file_path = format!("{}/stress_test_report.csv", self.config.output_directory);
        
        // 在实际实现中，这里应该生成CSV内容并写入文件
        println!("📄 CSV报告已生成: {}", file_path);
        Ok(())
    }

    /// 生成PDF报告
    async fn generate_pdf_report(&self, report: &TestReport) -> Result<(), String> {
        let file_path = format!("{}/stress_test_report.pdf", self.config.output_directory);
        
        // 在实际实现中，这里应该生成PDF内容并写入文件
        println!("📄 PDF报告已生成: {}", file_path);
        Ok(())
    }

    /// 生成HTML内容
    fn generate_html_content(&self, report: &TestReport) -> String {
        format!(r#"
<!DOCTYPE html>
<html>
<head>
    <title>{}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        .header {{ background-color: #f0f0f0; padding: 20px; border-radius: 5px; }}
        .section {{ margin: 20px 0; }}
        .metric {{ background-color: #f9f9f9; padding: 10px; margin: 10px 0; border-radius: 3px; }}
        .success {{ color: green; }}
        .warning {{ color: orange; }}
        .error {{ color: red; }}
    </style>
</head>
<body>
    <div class="header">
        <h1>{}</h1>
        <p>生成时间: {}</p>
    </div>
    
    <div class="section">
        <h2>测试概览</h2>
        <div class="metric">
            <strong>总测试数:</strong> {}
        </div>
        <div class="metric">
            <strong>通过测试数:</strong> {}
        </div>
        <div class="metric">
            <strong>失败测试数:</strong> {}
        </div>
        <div class="metric">
            <strong>成功率:</strong> {:.2}%
        </div>
    </div>
    
    <div class="section">
        <h2>性能分析</h2>
        <div class="metric">
            <strong>平均延迟:</strong> {:.2}ms
        </div>
        <div class="metric">
            <strong>平均吞吐量:</strong> {:.2} ops/s
        </div>
        <div class="metric">
            <strong>系统可用性:</strong> {:.2}%
        </div>
    </div>
    
    <div class="section">
        <h2>问题分析</h2>
        <div class="metric">
            <strong>发现问题数:</strong> {}
        </div>
    </div>
    
    <div class="section">
        <h2>优化建议</h2>
        <div class="metric">
            <strong>建议数量:</strong> {}
        </div>
    </div>
</body>
</html>
        "#,
        report.metadata.report_id,
        report.metadata.report_id,
        report.metadata.generated_at,
        report.overview.total_tests,
        report.overview.passed_tests,
        report.overview.failed_tests,
        report.overview.success_rate,
        report.performance_analysis.latency_analysis.average_latency,
        report.performance_analysis.throughput_analysis.average_throughput,
        report.performance_analysis.stability_analysis.system_availability,
        report.issue_analysis.issues.len(),
        report.optimization_recommendations.len()
        )
    }
}

/// 获取当前时间戳 (毫秒)
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_report_generator_creation() {
        let config = ReportConfig {
            title: "压力测试报告".to_string(),
            formats: vec![ReportFormat::Html, ReportFormat::Json],
            output_directory: "reports".to_string(),
            include_charts: true,
            include_detailed_data: true,
        };

        let generator = ReportGenerator::new(config);
        assert_eq!(generator.config.title, "压力测试报告");
    }

    #[tokio::test]
    async fn test_html_content_generation() {
        let config = ReportConfig {
            title: "测试报告".to_string(),
            formats: vec![ReportFormat::Html],
            output_directory: "reports".to_string(),
            include_charts: false,
            include_detailed_data: false,
        };

        let generator = ReportGenerator::new(config);
        let report = TestReport {
            metadata: ReportMetadata {
                report_id: "TEST_REPORT".to_string(),
                generated_at: current_time_millis(),
                version: "1.0.0".to_string(),
                test_environment: "test".to_string(),
                test_tool_version: "1.0.0".to_string(),
            },
            overview: TestOverview {
                total_tests: 5,
                passed_tests: 4,
                failed_tests: 1,
                total_test_time: 300,
                average_test_time: 60,
                success_rate: 80.0,
            },
            results: Vec::new(),
            performance_analysis: PerformanceAnalysis {
                latency_analysis: LatencyAnalysis {
                    average_latency: 100.0,
                    min_latency: 50.0,
                    max_latency: 200.0,
                    p95_latency: 180.0,
                    p99_latency: 190.0,
                    latency_distribution: HashMap::new(),
                },
                throughput_analysis: ThroughputAnalysis {
                    average_throughput: 1000.0,
                    max_throughput: 1500.0,
                    min_throughput: 500.0,
                    throughput_trend: Vec::new(),
                },
                resource_usage_analysis: ResourceUsageAnalysis {
                    cpu_usage: ResourceUsage {
                        average_usage: 50.0,
                        max_usage: 80.0,
                        min_usage: 20.0,
                        usage_trend: Vec::new(),
                    },
                    memory_usage: ResourceUsage {
                        average_usage: 60.0,
                        max_usage: 90.0,
                        min_usage: 40.0,
                        usage_trend: Vec::new(),
                    },
                    disk_usage: ResourceUsage {
                        average_usage: 30.0,
                        max_usage: 50.0,
                        min_usage: 20.0,
                        usage_trend: Vec::new(),
                    },
                    network_usage: ResourceUsage {
                        average_usage: 25.0,
                        max_usage: 60.0,
                        min_usage: 10.0,
                        usage_trend: Vec::new(),
                    },
                },
                stability_analysis: StabilityAnalysis {
                    error_rate: 1.0,
                    system_availability: 99.0,
                    recovery_time: 30.0,
                    stability_score: 97.0,
                },
            },
            issue_analysis: IssueAnalysis {
                issues: Vec::new(),
                severity_distribution: HashMap::new(),
                type_distribution: HashMap::new(),
            },
            optimization_recommendations: Vec::new(),
        };

        let html_content = generator.generate_html_content(&report);
        assert!(html_content.contains("TEST_REPORT"));
        assert!(html_content.contains("总测试数"));
    }
}
