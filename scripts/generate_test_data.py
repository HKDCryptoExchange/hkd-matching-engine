#!/usr/bin/env python3
"""
Peak Pilot Core Engine 测试数据生成器
用于生成各种类型的测试数据，包括订单、交易、市场数据等
"""

import json
import time
import random
import argparse
import sys
from datetime import datetime, timedelta
from typing import List, Dict, Any

class TestDataGenerator:
    """测试数据生成器"""
    
    def __init__(self):
        self.symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT', 'LINKUSDT', 'UNIUSDT']
        self.sides = ['BUY', 'SELL']
        self.order_types = ['LIMIT', 'MARKET', 'STOP_LIMIT', 'STOP_MARKET']
        self.time_in_force = ['GTC', 'IOC', 'FOK', 'GTD']
        self.order_statuses = ['NEW', 'PARTIALLY_FILLED', 'FILLED', 'CANCELLED', 'REJECTED']
        self.trade_statuses = ['EXECUTED', 'SETTLED', 'FAILED']
        
        # 基础价格
        self.base_prices = {
            'BTCUSDT': 50000,
            'ETHUSDT': 3000,
            'ADAUSDT': 0.5,
            'DOTUSDT': 20,
            'LINKUSDT': 15,
            'UNIUSDT': 25
        }
        
        # 价格波动范围
        self.price_volatility = 0.02  # 2%
        
        # 数量范围
        self.quantity_ranges = {
            'BTCUSDT': (0.001, 10),
            'ETHUSDT': (0.01, 100),
            'ADAUSDT': (1, 10000),
            'DOTUSDT': (0.1, 1000),
            'LINKUSDT': (0.1, 1000),
            'UNIUSDT': (0.1, 1000)
        }
    
    def generate_order_id(self) -> str:
        """生成订单ID"""
        timestamp = int(time.time() * 1000)
        random_suffix = random.randint(1000, 9999)
        return f"ORDER_{timestamp}_{random_suffix}"
    
    def generate_trade_id(self) -> str:
        """生成交易ID"""
        timestamp = int(time.time() * 1000)
        random_suffix = random.randint(1000, 9999)
        return f"TRADE_{timestamp}_{random_suffix}"
    
    def generate_user_id(self) -> str:
        """生成用户ID"""
        return f"USER_{random.randint(1, 10000)}"
    
    def generate_price(self, symbol: str) -> float:
        """生成价格"""
        base_price = self.base_prices.get(symbol, 100)
        volatility = random.uniform(-self.price_volatility, self.price_volatility)
        price = base_price * (1 + volatility)
        return round(price, 8)
    
    def generate_quantity(self, symbol: str) -> float:
        """生成数量"""
        min_qty, max_qty = self.quantity_ranges.get(symbol, (0.1, 100))
        quantity = random.uniform(min_qty, max_qty)
        return round(quantity, 8)
    
    def generate_timestamp(self, days_ago: int = 0) -> int:
        """生成时间戳"""
        if days_ago > 0:
            dt = datetime.now() - timedelta(days=days_ago)
            return int(dt.timestamp() * 1000)
        return int(time.time() * 1000)
    
    def generate_order_data(self, count: int = 1000) -> List[Dict[str, Any]]:
        """生成订单数据"""
        orders = []
        
        for _ in range(count):
            symbol = random.choice(self.symbols)
            side = random.choice(self.sides)
            order_type = random.choice(self.order_types)
            time_in_force = random.choice(self.time_in_force)
            status = random.choice(self.order_statuses)
            
            order = {
                "order_id": self.generate_order_id(),
                "user_id": self.generate_user_id(),
                "symbol": symbol,
                "side": side,
                "type": order_type,
                "quantity": self.generate_quantity(symbol),
                "price": self.generate_price(symbol) if order_type == "LIMIT" else None,
                "time_in_force": time_in_force,
                "status": status,
                "timestamp": self.generate_timestamp(),
                "created_at": self.generate_timestamp(),
                "updated_at": self.generate_timestamp()
            }
            
            orders.append(order)
        
        return orders
    
    def generate_trade_data(self, count: int = 500) -> List[Dict[str, Any]]:
        """生成交易数据"""
        trades = []
        
        for _ in range(count):
            symbol = random.choice(self.symbols)
            side = random.choice(self.sides)
            status = random.choice(self.trade_statuses)
            
            trade = {
                "trade_id": self.generate_trade_id(),
                "taker_order_id": self.generate_order_id(),
                "maker_order_id": self.generate_order_id(),
                "symbol": symbol,
                "side": side,
                "price": self.generate_price(symbol),
                "quantity": self.generate_quantity(symbol),
                "taker_user_id": self.generate_user_id(),
                "maker_user_id": self.generate_user_id(),
                "status": status,
                "timestamp": self.generate_timestamp(),
                "executed_at": self.generate_timestamp()
            }
            
            trades.append(trade)
        
        return trades
    
    def generate_market_data(self, count: int = 1000) -> List[Dict[str, Any]]:
        """生成市场数据"""
        market_data = []
        
        for _ in range(count):
            symbol = random.choice(self.symbols)
            base_price = self.base_prices.get(symbol, 100)
            
            # 生成买卖价格
            bid_price = base_price * (1 - random.uniform(0, 0.01))
            ask_price = base_price * (1 + random.uniform(0, 0.01))
            last_price = random.uniform(bid_price, ask_price)
            
            data = {
                "symbol": symbol,
                "timestamp": self.generate_timestamp(),
                "best_bid": round(bid_price, 8),
                "best_ask": round(ask_price, 8),
                "last_price": round(last_price, 8),
                "volume": random.uniform(1000, 100000),
                "price_change_24h": random.uniform(-0.1, 0.1),
                "volume_24h": random.uniform(1000000, 10000000)
            }
            
            market_data.append(data)
        
        return market_data
    
    def generate_orderbook_data(self, count: int = 100) -> List[Dict[str, Any]]:
        """生成订单簿数据"""
        orderbooks = []
        
        for _ in range(count):
            symbol = random.choice(self.symbols)
            base_price = self.base_prices.get(symbol, 100)
            
            # 生成买卖订单
            bids = []
            asks = []
            
            for i in range(10):
                bid_price = base_price * (1 - (i + 1) * 0.001)
                ask_price = base_price * (1 + (i + 1) * 0.001)
                
                bids.append({
                    "price": round(bid_price, 8),
                    "quantity": self.generate_quantity(symbol)
                })
                
                asks.append({
                    "price": round(ask_price, 8),
                    "quantity": self.generate_quantity(symbol)
                })
            
            orderbook = {
                "symbol": symbol,
                "timestamp": self.generate_timestamp(),
                "bids": bids,
                "asks": asks
            }
            
            orderbooks.append(orderbook)
        
        return orderbooks
    
    def generate_user_data(self, count: int = 100) -> List[Dict[str, Any]]:
        """生成用户数据"""
        users = []
        
        for i in range(count):
            user = {
                "user_id": f"USER_{i+1}",
                "username": f"user_{i+1}",
                "email": f"user{i+1}@example.com",
                "status": random.choice(["ACTIVE", "INACTIVE", "SUSPENDED"]),
                "created_at": self.generate_timestamp(days_ago=random.randint(1, 365)),
                "last_login": self.generate_timestamp(days_ago=random.randint(0, 30)),
                "kyc_status": random.choice(["PENDING", "VERIFIED", "REJECTED"]),
                "trading_enabled": random.choice([True, False])
            }
            
            users.append(user)
        
        return users
    
    def generate_historical_data(self, symbol: str, days: int = 30) -> List[Dict[str, Any]]:
        """生成历史数据"""
        historical_data = []
        base_price = self.base_prices.get(symbol, 100)
        
        for day in range(days):
            for hour in range(24):
                timestamp = self.generate_timestamp(days_ago=days-day)
                timestamp += hour * 3600000  # 添加小时
                
                # 生成OHLCV数据
                open_price = base_price * (1 + random.uniform(-0.05, 0.05))
                close_price = open_price * (1 + random.uniform(-0.02, 0.02))
                high_price = max(open_price, close_price) * (1 + random.uniform(0, 0.01))
                low_price = min(open_price, close_price) * (1 - random.uniform(0, 0.01))
                volume = random.uniform(1000, 10000)
                
                data = {
                    "symbol": symbol,
                    "timestamp": timestamp,
                    "open": round(open_price, 8),
                    "high": round(high_price, 8),
                    "low": round(low_price, 8),
                    "close": round(close_price, 8),
                    "volume": round(volume, 8)
                }
                
                historical_data.append(data)
        
        return historical_data

def main():
    """主函数"""
    parser = argparse.ArgumentParser(description='Peak Pilot Core Engine 测试数据生成器')
    parser.add_argument('--type', choices=['orders', 'trades', 'market', 'orderbook', 'users', 'historical'], 
                       default='all', help='生成数据类型')
    parser.add_argument('--count', type=int, default=1000, help='生成数据数量')
    parser.add_argument('--symbol', type=str, help='指定交易对（仅用于历史数据）')
    parser.add_argument('--days', type=int, default=30, help='历史数据天数（仅用于历史数据）')
    parser.add_argument('--output', type=str, help='输出文件路径')
    
    args = parser.parse_args()
    
    generator = TestDataGenerator()
    
    print(f"🚀 开始生成测试数据...")
    print(f"📊 数据类型: {args.type}")
    print(f"📈 数据数量: {args.count}")
    
    if args.type == 'all':
        # 生成所有类型的数据
        print("📋 生成订单数据...")
        orders = generator.generate_order_data(args.count)
        with open('test_orders.json', 'w') as f:
            json.dump(orders, f, indent=2)
        print(f"✅ 订单数据生成完成: {len(orders)} 条记录")
        
        print("📋 生成交易数据...")
        trades = generator.generate_trade_data(args.count // 2)
        with open('test_trades.json', 'w') as f:
            json.dump(trades, f, indent=2)
        print(f"✅ 交易数据生成完成: {len(trades)} 条记录")
        
        print("📋 生成市场数据...")
        market_data = generator.generate_market_data(args.count)
        with open('test_market_data.json', 'w') as f:
            json.dump(market_data, f, indent=2)
        print(f"✅ 市场数据生成完成: {len(market_data)} 条记录")
        
        print("📋 生成订单簿数据...")
        orderbooks = generator.generate_orderbook_data(args.count // 10)
        with open('test_orderbooks.json', 'w') as f:
            json.dump(orderbooks, f, indent=2)
        print(f"✅ 订单簿数据生成完成: {len(orderbooks)} 条记录")
        
        print("📋 生成用户数据...")
        users = generator.generate_user_data(args.count // 10)
        with open('test_users.json', 'w') as f:
            json.dump(users, f, indent=2)
        print(f"✅ 用户数据生成完成: {len(users)} 条记录")
        
    elif args.type == 'orders':
        orders = generator.generate_order_data(args.count)
        output_file = args.output or 'test_orders.json'
        with open(output_file, 'w') as f:
            json.dump(orders, f, indent=2)
        print(f"✅ 订单数据生成完成: {len(orders)} 条记录 -> {output_file}")
        
    elif args.type == 'trades':
        trades = generator.generate_trade_data(args.count)
        output_file = args.output or 'test_trades.json'
        with open(output_file, 'w') as f:
            json.dump(trades, f, indent=2)
        print(f"✅ 交易数据生成完成: {len(trades)} 条记录 -> {output_file}")
        
    elif args.type == 'market':
        market_data = generator.generate_market_data(args.count)
        output_file = args.output or 'test_market_data.json'
        with open(output_file, 'w') as f:
            json.dump(market_data, f, indent=2)
        print(f"✅ 市场数据生成完成: {len(market_data)} 条记录 -> {output_file}")
        
    elif args.type == 'orderbook':
        orderbooks = generator.generate_orderbook_data(args.count)
        output_file = args.output or 'test_orderbooks.json'
        with open(output_file, 'w') as f:
            json.dump(orderbooks, f, indent=2)
        print(f"✅ 订单簿数据生成完成: {len(orderbooks)} 条记录 -> {output_file}")
        
    elif args.type == 'users':
        users = generator.generate_user_data(args.count)
        output_file = args.output or 'test_users.json'
        with open(output_file, 'w') as f:
            json.dump(users, f, indent=2)
        print(f"✅ 用户数据生成完成: {len(users)} 条记录 -> {output_file}")
        
    elif args.type == 'historical':
        if not args.symbol:
            print("❌ 历史数据需要指定交易对 (--symbol)")
            sys.exit(1)
        
        historical_data = generator.generate_historical_data(args.symbol, args.days)
        output_file = args.output or f'test_historical_{args.symbol}.json'
        with open(output_file, 'w') as f:
            json.dump(historical_data, f, indent=2)
        print(f"✅ 历史数据生成完成: {len(historical_data)} 条记录 -> {output_file}")
    
    print("🎉 测试数据生成完成！")

if __name__ == "__main__":
    main()

