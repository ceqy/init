#!/bin/bash

# 迁移服务配置脚本
# 用法: ./scripts/migrate-service-config.sh <service-name>
# 例如: ./scripts/migrate-service-config.sh iam-identity

set -e

SERVICE_NAME=$1

if [ -z "$SERVICE_NAME" ]; then
    echo "❌ 错误: 请提供服务名称"
    echo "用法: $0 <service-name>"
    echo "例如: $0 iam-identity"
    exit 1
fi

SERVICE_DIR="services/$SERVICE_NAME"

if [ ! -d "$SERVICE_DIR" ]; then
    echo "❌ 错误: 服务目录不存在: $SERVICE_DIR"
    exit 1
fi

MAIN_RS="$SERVICE_DIR/src/main.rs"

if [ ! -f "$MAIN_RS" ]; then
    echo "❌ 错误: main.rs 不存在: $MAIN_RS"
    exit 1
fi

echo "🔧 迁移服务配置: $SERVICE_NAME"

# 1. 备份 main.rs
cp "$MAIN_RS" "$MAIN_RS.backup"
echo "✅ 已备份 main.rs"

# 2. 更新 main.rs 中的配置加载
# 查找并替换 config_dir 定义
if grep -q 'concat!(env!("CARGO_MANIFEST_DIR"), "/config")' "$MAIN_RS"; then
    # 删除 config_dir 行
    sed -i '' '/let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "\/config");/d' "$MAIN_RS"
    echo "✅ 已删除旧的 config_dir 定义"
fi

# 3. 更新 run_server 调用
if grep -q 'run_server(config_dir,' "$MAIN_RS"; then
    sed -i '' "s/run_server(config_dir,/run_server(\"config\", \"$SERVICE_NAME\",/" "$MAIN_RS"
    echo "✅ 已更新 run_server 调用"
elif grep -q 'run(config_dir,' "$MAIN_RS"; then
    sed -i '' "s/run(config_dir,/run(\"config\", \"$SERVICE_NAME\",/" "$MAIN_RS"
    echo "✅ 已更新 run 调用"
fi

# 4. 删除旧的服务配置目录（如果存在）
if [ -d "$SERVICE_DIR/config" ]; then
    echo "⚠️  发现旧配置目录: $SERVICE_DIR/config"
    echo "   建议手动检查后删除"
fi

# 5. 验证编译
echo "🔍 验证编译..."
if cargo check -p "$SERVICE_NAME" 2>&1 | grep -q "Finished"; then
    echo "✅ 编译成功"
    echo ""
    echo "🎉 迁移完成！"
    echo ""
    echo "测试运行:"
    echo "  cargo run -p $SERVICE_NAME"
    echo ""
    echo "如果有问题，可以恢复备份:"
    echo "  mv $MAIN_RS.backup $MAIN_RS"
else
    echo "❌ 编译失败，请检查错误"
    echo "恢复备份:"
    echo "  mv $MAIN_RS.backup $MAIN_RS"
    exit 1
fi
