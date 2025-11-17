#!/usr/bin/env python3
"""Test Peak Pilot API endpoints"""

import requests
import json
import time
import os

# Disable proxy for localhost testing
os.environ['NO_PROXY'] = 'localhost,127.0.0.1'
os.environ['no_proxy'] = 'localhost,127.0.0.1'

BASE_URL = "http://localhost:8080"

def test_health():
    """Test health check endpoint"""
    print("\n✅ Testing GET /api/v1/health")
    try:
        response = requests.get(f"{BASE_URL}/api/v1/health", timeout=5)
        print(f"   Status: {response.status_code}")
        print(f"   Response: {json.dumps(response.json(), indent=2)}")
        return response.status_code == 200
    except Exception as e:
        print(f"   ❌ Error: {e}")
        return False

def test_get_orderbook():
    """Test get orderbook endpoint"""
    print("\n✅ Testing GET /api/v1/orderbook/1 (BTCUSDT)")
    try:
        response = requests.get(f"{BASE_URL}/api/v1/orderbook/1", timeout=5)
        print(f"   Status: {response.status_code}")
        data = response.json()
        print(f"   Market ID: {data.get('market_id')}")
        print(f"   Bids: {len(data.get('bids', []))} levels")
        print(f"   Asks: {len(data.get('asks', []))} levels")
        print(f"   Last Price: {data.get('last_price', 'None')}")
        return response.status_code == 200
    except Exception as e:
        print(f"   ❌ Error: {e}")
        return False

def test_create_order():
    """Test create order endpoint"""
    print("\n✅ Testing POST /api/v1/orders")

    order_data = {
        "user_id": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
        "market_id": 1,
        "side": "buy",
        "price": "95000",
        "size": "0.1",
        "leverage": 10,
        "order_type": "limit",
        "signature": "0x" + "0" * 130,  # Dummy signature
        "timestamp": int(time.time())
    }

    try:
        response = requests.post(
            f"{BASE_URL}/api/v1/orders",
            json=order_data,
            headers={"Content-Type": "application/json"},
            timeout=5
        )
        print(f"   Status: {response.status_code}")
        if response.status_code == 200:
            data = response.json()
            print(f"   Order ID: {data.get('order_id')}")
            print(f"   Status: {data.get('status')}")
            print(f"   Filled Size: {data.get('filled_size')}")
            print(f"   Remaining Size: {data.get('remaining_size')}")
            return True, data.get('order_id')
        else:
            print(f"   Error: {response.text}")
            return False, None
    except Exception as e:
        print(f"   ❌ Error: {e}")
        return False, None

def test_cancel_order(order_id):
    """Test cancel order endpoint"""
    if not order_id:
        print("\n⏭️  Skipping cancel test (no order_id)")
        return False

    print(f"\n✅ Testing DELETE /api/v1/orders/{order_id}")
    try:
        response = requests.delete(f"{BASE_URL}/api/v1/orders/{order_id}", timeout=5)
        print(f"   Status: {response.status_code}")
        if response.status_code == 200:
            data = response.json()
            print(f"   Order ID: {data.get('order_id')}")
            print(f"   Status: {data.get('status')}")
            print(f"   Cancelled Size: {data.get('cancelled_size')}")
            return True
        else:
            print(f"   Error: {response.text}")
            return False
    except Exception as e:
        print(f"   ❌ Error: {e}")
        return False

def main():
    print("=" * 60)
    print("🚀 Peak Pilot API Endpoint Tests")
    print("=" * 60)

    results = []

    # Test 1: Health Check
    results.append(("Health Check", test_health()))

    # Test 2: Get Orderbook
    results.append(("Get Orderbook", test_get_orderbook()))

    # Test 3: Create Order
    success, order_id = test_create_order()
    results.append(("Create Order", success))

    # Test 4: Cancel Order
    if order_id:
        results.append(("Cancel Order", test_cancel_order(order_id)))

    # Test 5: Get Orderbook again (should see the order if not cancelled)
    print("\n✅ Testing GET /api/v1/orderbook/1 (after order placement)")
    results.append(("Get Orderbook (after)", test_get_orderbook()))

    # Summary
    print("\n" + "=" * 60)
    print("📊 Test Summary")
    print("=" * 60)
    passed = sum(1 for _, result in results if result)
    total = len(results)

    for test_name, result in results:
        status = "✅ PASS" if result else "❌ FAIL"
        print(f"   {status} - {test_name}")

    print(f"\n   Total: {passed}/{total} tests passed")
    print("=" * 60)

    return passed == total

if __name__ == "__main__":
    exit(0 if main() else 1)
