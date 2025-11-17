#!/bin/bash
set -e

echo "🚀 启动 Peak Pilot Core Engine 压力测试..."

# 检查依赖
check_dependencies() {
    echo "📋 检查依赖..."
    
    if ! command -v cargo &> /dev/null; then
        echo "❌ Cargo 未安装"
        exit 1
    fi
    
    echo "✅ 所有依赖已安装"
}

# 构建项目
build_project() {
    echo "🔨 构建项目..."
    cargo build --release --bin stress_test
    echo "✅ 项目构建完成"
}

# 创建报告目录
create_report_directory() {
    echo "📁 创建报告目录..."
    mkdir -p reports
    echo "✅ 报告目录创建完成"
}

# 运行压力测试
run_stress_tests() {
    echo "💪 运行压力测试..."
    
    # 运行压力测试
    cargo run --release --bin stress_test
    
    echo "✅ 压力测试完成"
}

# 生成测试报告
generate_report() {
    echo "📊 生成测试报告..."
    
    # 检查报告文件
    if [ -f "reports/stress_test_report.html" ]; then
        echo "✅ HTML报告已生成: reports/stress_test_report.html"
    fi
    
    if [ -f "reports/stress_test_report.json" ]; then
        echo "✅ JSON报告已生成: reports/stress_test_report.json"
    fi
    
    if [ -f "reports/stress_test_report.csv" ]; then
        echo "✅ CSV报告已生成: reports/stress_test_report.csv"
    fi
}

# 显示测试结果
show_results() {
    echo "📈 测试结果概览..."
    
    if [ -f "reports/stress_test_report.json" ]; then
        echo "📊 从JSON报告提取关键指标..."
        # 这里可以添加jq命令来解析JSON报告
        echo "   报告文件: reports/stress_test_report.json"
    fi
    
    echo "📁 查看详细报告:"
    echo "   - HTML报告: reports/stress_test_report.html"
    echo "   - JSON报告: reports/stress_test_report.json"
    echo "   - CSV报告: reports/stress_test_report.csv"
}

# 清理函数
cleanup() {
    echo "🧹 清理临时文件..."
    # 清理临时文件
    echo "✅ 清理完成"
}

# 主函数
main() {
    echo "🎯 Peak Pilot Core Engine 压力测试套件"
    echo "======================================"
    
    # 设置清理陷阱
    trap cleanup EXIT
    
    check_dependencies
    build_project
    create_report_directory
    run_stress_tests
    generate_report
    show_results
    
    echo ""
    echo "🎉 压力测试完成！"
    echo "📊 查看报告: reports/stress_test_report.html"
    echo "📁 测试数据: reports/"
}

# 运行主函数
main "$@"
