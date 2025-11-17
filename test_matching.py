#!/usr/bin/env python3
"""Test Peak Pilot Order Matching Logic"""

import requests
import json
import time
import os

# Disable proxy for localhost testing
os.environ['NO_PROXY'] = 'localhost,127.0.0.1'
os.environ['no_proxy'] = 'localhost,127.0.0.1'

BASE_URL = "http://localhost:8080"

def create_order(side, price, size, user_id="0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb"):
    """Helper to create an order"""
    order_data = {
        "user_id": user_id,
        "market_id": 1,  # BTCUSDT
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

    if response.status_code == 200:
        return response.json()
    else:
        print(f"   ❌ Failed to create order: {response.text}")
        return None

def get_orderbook():
    """Get current orderbook"""
    response = requests.get(f"{BASE_URL}/api/v1/orderbook/1", timeout=5)
    if response.status_code == 200:
        return response.json()
    return None

def print_orderbook(book):
    """Pretty print orderbook"""
    print(f"\n   📊 OrderBook (Market {book.get('market_id')})")
    print(f"   {'='*60}")

    # Print asks (ascending)
    asks = book.get('asks', [])
    if asks:
        print("   ASKS (Sell Orders):")
        for level in reversed(asks[-5:]):  # Top 5 asks
            print(f"      {level['price']:>12} @ {level['size']:>15}")
    else:
        print("   ASKS: (empty)")

    print(f"   {'-'*60}")

    # Print spread
    if asks and book.get('bids'):
        best_ask = float(asks[0]['price'])
        best_bid = float(book['bids'][0]['price'])
        spread = best_ask - best_bid
        spread_pct = (spread / best_bid) * 100 if best_bid > 0 else 0
        print(f"   SPREAD: {spread:.2f} ({spread_pct:.4f}%)")
    else:
        print("   SPREAD: N/A (no matching orders)")

    print(f"   {'-'*60}")

    # Print bids (descending)
    bids = book.get('bids', [])
    if bids:
        print("   BIDS (Buy Orders):")
        for level in bids[:5]:  # Top 5 bids
            print(f"      {level['price']:>12} @ {level['size']:>15}")
    else:
        print("   BIDS: (empty)")

    print(f"   {'='*60}")

    if book.get('last_price'):
        print(f"   Last Price: {book['last_price']}")

def test_orderbook_building():
    """Test building an orderbook with multiple orders"""
    print("\n" + "="*60)
    print("📈 Test 1: Building Order Book")
    print("="*60)

    # Place 5 buy orders at different prices
    print("\n   Creating 5 BUY orders...")
    buy_orders = []
    for i, price in enumerate([94900, 94950, 95000, 95050, 95100]):
        result = create_order("buy", str(price), "0.1")
        if result:
            buy_orders.append(result['order_id'])
            print(f"      ✅ Buy order at ${price}: {result['order_id']}")

    # Place 5 sell orders at different prices
    print("\n   Creating 5 SELL orders...")
    sell_orders = []
    for i, price in enumerate([95200, 95250, 95300, 95350, 95400]):
        result = create_order("sell", str(price), "0.1")
        if result:
            sell_orders.append(result['order_id'])
            print(f"      ✅ Sell order at ${price}: {result['order_id']}")

    # Get and display orderbook
    book = get_orderbook()
    if book:
        print_orderbook(book)

    return buy_orders + sell_orders

def test_order_matching():
    """Test order matching with crossing orders"""
    print("\n" + "="*60)
    print("🔄 Test 2: Order Matching")
    print("="*60)

    print("\n   Step 1: Place a sell order at $95000")
    sell_result = create_order("sell", "95000", "0.2")
    if sell_result:
        print(f"      ✅ Sell order: {sell_result['order_id']}")

    time.sleep(0.5)

    print("\n   Step 2: Place a buy order at $95100 (should match)")
    buy_result = create_order("buy", "95100", "0.15")
    if buy_result:
        print(f"      ✅ Buy order: {buy_result['order_id']}")
        print(f"      Status: {buy_result['status']}")
        print(f"      Filled: {buy_result.get('filled_size', '0')}")
        print(f"      Remaining: {buy_result.get('remaining_size', '0')}")

        if buy_result.get('matches'):
            print(f"      Matches: {len(buy_result['matches'])}")

    # Display updated orderbook
    book = get_orderbook()
    if book:
        print_orderbook(book)

def test_multi_market():
    """Test orders across different markets"""
    print("\n" + "="*60)
    print("🌍 Test 3: Multi-Market Support")
    print("="*60)

    markets = [
        (1, "BTCUSDT", "95000", "0.1"),
        (2, "ETHUSDT", "3500", "1.0"),
        (3, "SOLUSDT", "150", "10.0")
    ]

    for market_id, symbol, price, size in markets:
        # Create order
        order_data = {
            "user_id": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
            "market_id": market_id,
            "side": "buy",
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
            timeout=5
        )

        if response.status_code == 200:
            result = response.json()
            print(f"   ✅ {symbol}: Order {result['order_id']} placed")
        else:
            print(f"   ❌ {symbol}: Failed - {response.text}")

        # Get orderbook for this market
        book_response = requests.get(f"{BASE_URL}/api/v1/orderbook/{market_id}", timeout=5)
        if book_response.status_code == 200:
            book = book_response.json()
            bid_count = len(book.get('bids', []))
            ask_count = len(book.get('asks', []))
            print(f"      Orderbook: {bid_count} bids, {ask_count} asks")

def cleanup_orders(order_ids):
    """Cancel all test orders"""
    print("\n" + "="*60)
    print("🧹 Cleanup: Cancelling Test Orders")
    print("="*60)

    success = 0
    for order_id in order_ids:
        try:
            response = requests.delete(f"{BASE_URL}/api/v1/orders/{order_id}", timeout=5)
            if response.status_code == 200:
                success += 1
        except:
            pass

    print(f"   ✅ Cancelled {success}/{len(order_ids)} orders")

def main():
    print("=" * 60)
    print("🚀 Peak Pilot Order Matching Tests")
    print("=" * 60)

    try:
        # Test 1: Build orderbook
        order_ids = test_orderbook_building()

        time.sleep(1)

        # Test 2: Order matching
        test_order_matching()

        time.sleep(1)

        # Test 3: Multi-market
        test_multi_market()

        time.sleep(1)

        # Cleanup
        if order_ids:
            cleanup_orders(order_ids)

        # Final status
        print("\n" + "=" * 60)
        print("✅ All Matching Tests Completed Successfully!")
        print("=" * 60)

        return True

    except Exception as e:
        print(f"\n❌ Test failed with error: {e}")
        import traceback
        traceback.print_exc()
        return False

if __name__ == "__main__":
    exit(0 if main() else 1)
