import json
import time
import traceback

import redis
import pymysql


# =========================
# RETRY CONNECT REDIS
# =========================
def get_redis():
    for i in range(30):
        try:
            client = redis.Redis(
                host="redis",
                port=6379,
                decode_responses=True
            )
            client.ping()
            print("Redis connected")
            return client
        except Exception as e:
            print(f"[Redis] waiting... {e}")
            time.sleep(2)

    raise Exception("Redis connection failed")


# =========================
# RETRY CONNECT MYSQL
# =========================
def get_db():
    for i in range(30):
        try:
            conn = pymysql.connect(
                host="mysql",
                port=3306,
                user="root",
                password="root",
                database="payment_platform",
                autocommit=False,
                cursorclass=pymysql.cursors.DictCursor
            )
            print("MySQL connected")
            return conn
        except Exception as e:
            print(f"[MySQL] waiting... {e}")
            time.sleep(2)

    raise Exception("MySQL connection failed")


# =========================
# INIT CONNECTIONS
# =========================
redis_client = get_redis()
db = get_db()

print("worker started")


# =========================
# MAIN LOOP
# =========================
while True:
    try:
        queue = redis_client.brpop("payment_queue", timeout=10)

        if not queue:
            continue

        _, payload = queue
        data = json.loads(payload)

        retry_count = data.get("retry_count", 0)

        print("received:", data)

        transaction_id = data["transaction_id"]
        payment_status = data["payment_status"]
        paid_at = data["paid_at"][:19]

        cursor = db.cursor()

        try:
            # =========================
            # TRANSACTION START
            # =========================
            db.begin()

            payment_query = """
                UPDATE payments
                SET payment_status=%s,
                    paid_at=%s
                WHERE transaction_id=%s
            """

            cursor.execute(
                payment_query,
                (payment_status, paid_at, transaction_id)
            )

            order_query = """
                UPDATE orders
                SET status='PAID'
                WHERE id=(
                    SELECT order_id
                    FROM payments
                    WHERE transaction_id=%s
                )
            """

            cursor.execute(order_query, (transaction_id,))

            db.commit()

            print("success")

        except Exception as db_err:
            db.rollback()
            raise db_err

    except Exception as e:
        print("worker failed")
        traceback.print_exc()

        retry_count += 1
        data["retry_count"] = retry_count

        # =========================
        # DEAD LETTER QUEUE
        # =========================
        if retry_count >= 3:
            redis_client.lpush(
                "dead_letter_queue",
                json.dumps(data)
            )
            print("moved to DLQ")
        else:
            redis_client.lpush(
                "payment_queue",
                json.dumps(data)
            )
            print("retry queued")

        # optional backoff กัน loop ถี่เกิน
        time.sleep(1)

    time.sleep(1)