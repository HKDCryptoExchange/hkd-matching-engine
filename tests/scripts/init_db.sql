-- Peak Pilot Core Engine 测试数据库初始化脚本

-- 创建测试表
CREATE TABLE IF NOT EXISTS test_orders (
    id VARCHAR(255) PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    side VARCHAR(10) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    status VARCHAR(20) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_trades (
    id VARCHAR(255) PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    buyer_id VARCHAR(255) NOT NULL,
    seller_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_users (
    id VARCHAR(255) PRIMARY KEY,
    username VARCHAR(100) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    balance DECIMAL(20, 8) DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_market_data (
    id SERIAL PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    volume DECIMAL(20, 8) NOT NULL,
    timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_orders_symbol ON test_orders(symbol);
CREATE INDEX IF NOT EXISTS idx_orders_status ON test_orders(status);
CREATE INDEX IF NOT EXISTS idx_trades_symbol ON test_trades(symbol);
CREATE INDEX IF NOT EXISTS idx_market_data_symbol ON test_market_data(symbol);
CREATE INDEX IF NOT EXISTS idx_market_data_timestamp ON test_market_data(timestamp);

-- 插入测试数据
INSERT INTO test_users (id, username, email, balance) VALUES
('user_1', 'test_user_1', 'user1@test.com', 10000.0),
('user_2', 'test_user_2', 'user2@test.com', 5000.0),
('user_3', 'test_user_3', 'user3@test.com', 15000.0)
ON CONFLICT (id) DO NOTHING;

-- 插入测试市场数据
INSERT INTO test_market_data (symbol, price, volume) VALUES
('BTCUSDT', 50000.0, 100.0),
('ETHUSDT', 3000.0, 200.0),
('ADAUSDT', 0.5, 1000.0),
('DOTUSDT', 20.0, 500.0)
ON CONFLICT DO NOTHING;
