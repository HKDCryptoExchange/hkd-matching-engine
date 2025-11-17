#!/usr/bin/env python3

import json
import random
import time
from datetime import datetime, timedelta

def generate_test_orders(count=1000):
    """生成测试订单数据"""
    orders = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    sides = ['BUY', 'SELL']
    statuses = ['NEW', 'PARTIALLY_FILLED', 'FILLED', 'CANCELLED']
    
    for i in range(count):
        order = {
            'id': f'ORDER_{i:06d}',
            'symbol': random.choice(symbols),
            'side': random.choice(sides),
            'price': round(random.uniform(0.1, 100000), 8),
            'quantity': round(random.uniform(0.001, 1000), 8),
            'status': random.choice(statuses),
            'created_at': datetime.now().isoformat(),
            'updated_at': datetime.now().isoformat()
        }
        orders.append(order)
    
    return orders

def generate_test_trades(count=500):
    """生成测试交易数据"""
    trades = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    
    for i in range(count):
        trade = {
            'id': f'TRADE_{i:06d}',
            'symbol': random.choice(symbols),
            'price': round(random.uniform(0.1, 100000), 8),
            'quantity': round(random.uniform(0.001, 1000), 8),
            'buyer_id': f'USER_{random.randint(1, 100):03d}',
            'seller_id': f'USER_{random.randint(1, 100):03d}',
            'created_at': datetime.now().isoformat()
        }
        trades.append(trade)
    
    return trades

def generate_test_market_data(count=10000):
    """生成测试市场数据"""
    market_data = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    
    base_prices = {
        'BTCUSDT': 50000,
        'ETHUSDT': 3000,
        'ADAUSDT': 0.5,
        'DOTUSDT': 20
    }
    
    for i in range(count):
        symbol = random.choice(symbols)
        base_price = base_prices[symbol]
        price = base_price * (1 + random.uniform(-0.1, 0.1))
        
        data_point = {
            'symbol': symbol,
            'price': round(price, 8),
            'volume': round(random.uniform(1, 1000), 8),
            'timestamp': datetime.now().isoformat()
        }
        market_data.append(data_point)
    
    return market_data

def main():
    print("📊 生成测试数据...")
    
    # 生成各种测试数据
    orders = generate_test_orders(1000)
    trades = generate_test_trades(500)
    market_data = generate_test_market_data(10000)
    
    # 保存到文件
    with open('tests/data/test_orders.json', 'w') as f:
        json.dump(orders, f, indent=2)
    
    with open('tests/data/test_trades.json', 'w') as f:
        json.dump(trades, f, indent=2)
    
    with open('tests/data/test_market_data.json', 'w') as f:
        json.dump(market_data, f, indent=2)
    
    print(f"✅ 测试数据生成完成:")
    print(f"  - 订单: {len(orders)} 条")
    print(f"  - 交易: {len(trades)} 条")
    print(f"  - 市场数据: {len(market_data)} 条")

if __name__ == '__main__':
    main()
