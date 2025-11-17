#!/bin/bash
set -e

echo "🚀 启动 Peak Pilot Core Engine 性能测试..."

# 检查依赖
check_dependencies() {
    echo "📋 检查依赖..."
    
    if ! command -v cargo &> /dev/null; then
        echo "❌ Cargo 未安装"
        exit 1
    fi
    
    if ! command -v wrk &> /dev/null; then
        echo "❌ wrk 未安装，请安装: brew install wrk"
        exit 1
    fi
    
    if ! command -v k6 &> /dev/null; then
        echo "❌ k6 未安装，请安装: brew install k6"
        exit 1
    fi
    
    echo "✅ 所有依赖已安装"
}

# 构建项目
build_project() {
    echo "🔨 构建项目..."
    cargo build --release --bin performance_test
    echo "✅ 项目构建完成"
}

# 运行基准测试
run_benchmarks() {
    echo "📊 运行基准测试..."
    
    echo "  - 运行 Criterion 基准测试..."
    cargo bench --bench benches
    
    echo "  - 运行内存分配基准测试..."
    cargo run --release --bin performance_test -- --benchmark memory
    
    echo "  - 运行订单处理基准测试..."
    cargo run --release --bin performance_test -- --benchmark order
    
    echo "✅ 基准测试完成"
}

# 运行负载测试
run_load_tests() {
    echo "📈 运行负载测试..."
    
    # 启动服务器（假设在后台运行）
    echo "  - 启动测试服务器..."
    cargo run --release --bin performance_test -- --server &
    SERVER_PID=$!
    
    # 等待服务器启动
    sleep 5
    
    # 运行 wrk 负载测试
    echo "  - 运行 wrk 负载测试..."
    wrk -t12 -c400 -d30s --latency http://localhost:8080/api/v1/health
    
    # 运行 k6 负载测试
    echo "  - 运行 k6 负载测试..."
    k6 run scripts/k6_load_test.js
    
    # 停止服务器
    kill $SERVER_PID 2>/dev/null || true
    
    echo "✅ 负载测试完成"
}

# 运行压力测试
run_stress_tests() {
    echo "💪 运行压力测试..."
    
    # 启动服务器
    echo "  - 启动测试服务器..."
    cargo run --release --bin performance_test -- --server &
    SERVER_PID=$!
    
    # 等待服务器启动
    sleep 5
    
    # 运行高并发压力测试
    echo "  - 运行高并发压力测试..."
    wrk -t16 -c1000 -d60s --latency http://localhost:8080/api/v1/health
    
    # 运行 k6 压力测试
    echo "  - 运行 k6 压力测试..."
    k6 run scripts/k6_load_test.js --stage 2m:200,5m:200,2m:0
    
    # 停止服务器
    kill $SERVER_PID 2>/dev/null || true
    
    echo "✅ 压力测试完成"
}

# 运行稳定性测试
run_stability_tests() {
    echo "⏰ 运行稳定性测试..."
    
    # 启动服务器
    echo "  - 启动测试服务器..."
    cargo run --release --bin performance_test -- --server &
    SERVER_PID=$!
    
    # 等待服务器启动
    sleep 5
    
    # 运行长时间稳定性测试
    echo "  - 运行长时间稳定性测试..."
    wrk -t8 -c200 -d300s --latency http://localhost:8080/api/v1/health
    
    # 停止服务器
    kill $SERVER_PID 2>/dev/null || true
    
    echo "✅ 稳定性测试完成"
}

# 运行并发测试
run_concurrency_tests() {
    echo "🔄 运行并发测试..."
    
    # 启动服务器
    echo "  - 启动测试服务器..."
    cargo run --release --bin performance_test -- --server &
    SERVER_PID=$!
    
    # 等待服务器启动
    sleep 5
    
    # 运行并发测试
    echo "  - 运行并发测试..."
    k6 run scripts/k6_load_test.js --stage 1m:100,3m:100,1m:0
    
    # 停止服务器
    kill $SERVER_PID 2>/dev/null || true
    
    echo "✅ 并发测试完成"
}

# 运行峰值测试
run_spike_tests() {
    echo "⚡ 运行峰值测试..."
    
    # 启动服务器
    echo "  - 启动测试服务器..."
    cargo run --release --bin performance_test -- --server &
    SERVER_PID=$!
    
    # 等待服务器启动
    sleep 5
    
    # 运行峰值测试
    echo "  - 运行峰值测试..."
    k6 run scripts/k6_load_test.js --stage 30s:10,1m:10,30s:50,2m:50,30s:0
    
    # 停止服务器
    kill $SERVER_PID 2>/dev/null || true
    
    echo "✅ 峰值测试完成"
}

# 生成性能报告
generate_report() {
    echo "📊 生成性能报告..."
    
    # 创建报告目录
    mkdir -p reports
    
    # 收集性能数据
    echo "  - 收集性能数据..."
    
    # 生成 HTML 报告
    echo "  - 生成 HTML 报告..."
    cat > reports/performance_report.html << EOF
<!DOCTYPE html>
<html>
<head>
    <title>Peak Pilot Core Engine 性能测试报告</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .header { background-color: #f0f0f0; padding: 20px; border-radius: 5px; }
        .section { margin: 20px 0; }
        .metric { background-color: #f9f9f9; padding: 10px; margin: 10px 0; border-radius: 3px; }
        .success { color: green; }
        .warning { color: orange; }
        .error { color: red; }
    </style>
</head>
<body>
    <div class="header">
        <h1>Peak Pilot Core Engine 性能测试报告</h1>
        <p>生成时间: $(date)</p>
    </div>
    
    <div class="section">
        <h2>测试概览</h2>
        <div class="metric">
            <strong>测试类型:</strong> 基准测试、负载测试、压力测试、稳定性测试
        </div>
        <div class="metric">
            <strong>测试工具:</strong> Criterion、wrk、k6
        </div>
        <div class="metric">
            <strong>测试环境:</strong> macOS $(uname -r)
        </div>
    </div>
    
    <div class="section">
        <h2>性能指标</h2>
        <div class="metric">
            <strong>延迟目标:</strong> 订单处理P99 < 1ms, 订单匹配P99 < 500μs
        </div>
        <div class="metric">
            <strong>吞吐量目标:</strong> 订单处理TPS > 100,000
        </div>
        <div class="metric">
            <strong>资源利用率目标:</strong> CPU利用率 < 80%, 内存占用稳定
        </div>
    </div>
    
    <div class="section">
        <h2>测试结果</h2>
        <div class="metric">
            <strong>状态:</strong> <span class="success">✅ 测试完成</span>
        </div>
        <div class="metric">
            <strong>详细结果:</strong> 请查看控制台输出和生成的 JSON 文件
        </div>
    </div>
</body>
</html>
EOF
    
    echo "✅ 性能报告生成完成: reports/performance_report.html"
}

# 主函数
main() {
    echo "🎯 Peak Pilot Core Engine 性能测试套件"
    echo "=================================="
    
    check_dependencies
    build_project
    
    # 根据参数选择测试类型
    case "${1:-all}" in
        "benchmark")
            run_benchmarks
            ;;
        "load")
            run_load_tests
            ;;
        "stress")
            run_stress_tests
            ;;
        "stability")
            run_stability_tests
            ;;
        "concurrency")
            run_concurrency_tests
            ;;
        "spike")
            run_spike_tests
            ;;
        "all")
            run_benchmarks
            run_load_tests
            run_stress_tests
            run_stability_tests
            run_concurrency_tests
            run_spike_tests
            ;;
        *)
            echo "用法: $0 [benchmark|load|stress|stability|concurrency|spike|all]"
            exit 1
            ;;
    esac
    
    generate_report
    
    echo ""
    echo "🎉 性能测试完成！"
    echo "📊 查看报告: reports/performance_report.html"
    echo "📁 测试数据: 控制台输出和生成的 JSON 文件"
}

# 运行主函数
main "$@"

