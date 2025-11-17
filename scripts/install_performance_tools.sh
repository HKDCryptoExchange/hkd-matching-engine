#!/bin/bash
set -e

echo "🔧 安装 Peak Pilot Core Engine 性能测试工具..."

# 检查操作系统
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    echo "📱 检测到 macOS 系统"
    
    # 检查 Homebrew
    if ! command -v brew &> /dev/null; then
        echo "❌ Homebrew 未安装，请先安装 Homebrew"
        echo "   安装命令: /bin/bash -c \"\$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\""
        exit 1
    fi
    
    # 安装 wrk
    echo "📦 安装 wrk..."
    if ! command -v wrk &> /dev/null; then
        brew install wrk
    else
        echo "✅ wrk 已安装"
    fi
    
    # 安装 k6
    echo "📦 安装 k6..."
    if ! command -v k6 &> /dev/null; then
        brew install k6
    else
        echo "✅ k6 已安装"
    fi
    
    # 安装 Python3 (用于测试数据生成)
    echo "📦 检查 Python3..."
    if ! command -v python3 &> /dev/null; then
        brew install python3
    else
        echo "✅ Python3 已安装"
    fi
    
    # 安装 jq (用于 JSON 处理)
    echo "📦 检查 jq..."
    if ! command -v jq &> /dev/null; then
        brew install jq
    else
        echo "✅ jq 已安装"
    fi
    
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux
    echo "🐧 检测到 Linux 系统"
    
    # 检查包管理器
    if command -v apt-get &> /dev/null; then
        # Ubuntu/Debian
        echo "📦 使用 apt-get 安装工具..."
        
        # 更新包列表
        sudo apt-get update
        
        # 安装 wrk
        echo "📦 安装 wrk..."
        if ! command -v wrk &> /dev/null; then
            sudo apt-get install -y wrk
        else
            echo "✅ wrk 已安装"
        fi
        
        # 安装 k6
        echo "📦 安装 k6..."
        if ! command -v k6 &> /dev/null; then
            sudo apt-get install -y k6
        else
            echo "✅ k6 已安装"
        fi
        
        # 安装 Python3
        echo "📦 检查 Python3..."
        if ! command -v python3 &> /dev/null; then
            sudo apt-get install -y python3 python3-pip
        else
            echo "✅ Python3 已安装"
        fi
        
        # 安装 jq
        echo "📦 检查 jq..."
        if ! command -v jq &> /dev/null; then
            sudo apt-get install -y jq
        else
            echo "✅ jq 已安装"
        fi
        
    elif command -v yum &> /dev/null; then
        # CentOS/RHEL
        echo "📦 使用 yum 安装工具..."
        
        # 安装 wrk
        echo "📦 安装 wrk..."
        if ! command -v wrk &> /dev/null; then
            sudo yum install -y wrk
        else
            echo "✅ wrk 已安装"
        fi
        
        # 安装 k6
        echo "📦 安装 k6..."
        if ! command -v k6 &> /dev/null; then
            sudo yum install -y k6
        else
            echo "✅ k6 已安装"
        fi
        
        # 安装 Python3
        echo "📦 检查 Python3..."
        if ! command -v python3 &> /dev/null; then
            sudo yum install -y python3 python3-pip
        else
            echo "✅ Python3 已安装"
        fi
        
        # 安装 jq
        echo "📦 检查 jq..."
        if ! command -v jq &> /dev/null; then
            sudo yum install -y jq
        else
            echo "✅ jq 已安装"
        fi
        
    else
        echo "❌ 不支持的 Linux 发行版，请手动安装以下工具:"
        echo "   - wrk: https://github.com/wg/wrk"
        echo "   - k6: https://k6.io/docs/getting-started/installation/"
        echo "   - python3"
        echo "   - jq"
        exit 1
    fi
    
else
    echo "❌ 不支持的操作系统: $OSTYPE"
    echo "   请手动安装以下工具:"
    echo "   - wrk: https://github.com/wg/wrk"
    echo "   - k6: https://k6.io/docs/getting-started/installation/"
    echo "   - python3"
    echo "   - jq"
    exit 1
fi

# 验证安装
echo ""
echo "🔍 验证工具安装..."

tools=("wrk" "k6" "python3" "jq")
all_installed=true

for tool in "${tools[@]}"; do
    if command -v "$tool" &> /dev/null; then
        version=$($tool --version 2>/dev/null || $tool -V 2>/dev/null || echo "已安装")
        echo "✅ $tool: $version"
    else
        echo "❌ $tool: 未安装"
        all_installed=false
    fi
done

if [ "$all_installed" = true ]; then
    echo ""
    echo "🎉 所有性能测试工具安装完成！"
    echo ""
    echo "📋 可用工具:"
    echo "   - wrk: HTTP 负载测试工具"
    echo "   - k6: 现代负载测试工具"
    echo "   - python3: 测试数据生成"
    echo "   - jq: JSON 数据处理"
    echo ""
    echo "🚀 下一步:"
    echo "   1. 运行性能测试: ./scripts/run_performance_tests.sh"
    echo "   2. 查看测试报告: reports/performance_report.html"
else
    echo ""
    echo "❌ 部分工具安装失败，请检查错误信息并手动安装"
    exit 1
fi

