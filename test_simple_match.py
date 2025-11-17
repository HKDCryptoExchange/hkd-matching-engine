#!/usr/bin/env python3
"""Simple direct test of order matching"""

import requests
import json
import time
import os

os.environ['NO_PROXY'] = 'localhost,127.0.0.1'
os.environ['no_proxy'] = 'localhost,127.0.0.1'

BASE_URL = "http://localhost:8080"

def create_order(side, price, size):
    order_data = {
        "user_id": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
        "market_id": 1,
        "side": side,
        "price": price,
        "size": size,
        "leverage": 10,
        "order_type": "limit",
        "signature": "0x" + "0" * 130,
        "timestamp": int(time.time())
    }

    response = requests.post(
        f"{BASE_URL}/api/v1/orders",
        json=order_data,
        headers={"Content-Type": "application/json"},
        timeout=5
    )

    return response.json()

print("=" * 60)
print("🎯 Simple Order Matching Test")
print("=" * 60)

# Test 1: Place a SELL order at $95000
print("\n📝 Step 1: Place SELL order at $95000, size=0.5")
sell_result = create_order("sell", "95000", "0.5")
print(f"   Order ID: {sell_result['order_id']}")
print(f"   Status: {sell_result['status']}")
print(f"   Filled: {sell_result['filled_size']}")
print(f"   Remaining: {sell_result['remaining_size']}")

time.sleep(0.5)

# Test 2: Place a BUY order at $95500 (higher than sell, should match!)
print("\n📝 Step 2: Place BUY order at $95500, size=0.3")
print("   (Should match the sell order at $95000)")
buy_result = create_order("buy", "95500", "0.3")
print(f"   Order ID: {buy_result['order_id']}")
print(f"   Status: {buy_result['status']}")
print(f"   Filled: {buy_result['filled_size']}")
print(f"   Remaining: {buy_result['remaining_size']}")
print(f"   Average Price: {buy_result.get('average_price', 'N/A')}")
print(f"   Matches: {len(buy_result.get('matches', []))}")

if buy_result.get('matches'):
    print("\n   ✅ Match Details:")
    for i, match in enumerate(buy_result['matches'], 1):
        print(f"      Match #{i}:")
        print(f"         Price: {match['price']}")
        print(f"         Size: {match['size']}")
        print(f"         Trade ID: {match['match_id']}")
        print(f"         Maker Order: {match['maker_order_id']}")

# Verify the results
print("\n" + "=" * 60)
if buy_result['status'] == 'filled' or buy_result['status'] == 'partial':
    print("✅ SUCCESS: Order matching is working!")
    print(f"   Filled: {buy_result['filled_size']}")
    print(f"   Status: {buy_result['status']}")
else:
    print("❌ FAILED: No matching occurred")
    print(f"   Status: {buy_result['status']}")
    print(f"   Filled: {buy_result['filled_size']}")

print("=" * 60)
