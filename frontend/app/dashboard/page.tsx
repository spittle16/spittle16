"use client"

import { useEffect, useState } from "react"

import api from "@/services/api";

import { Order } from "@/types/order";

import { PaymentResponse } from "@/types/payment";

export default function DashboardPage(){

    const [user, setUser] = useState<any>();
    const [orders, setOrders] = useState<Order[]>([]);
    const [amount, setAmount] = useState("");
    const [loading, setLoading] = useState(false);
    useEffect(() => {
        fetchMe();
        fetchOrder();

        const interval = setInterval(() => {
            fetchOrder();
        }, 3000);
    }, []);

    const fetchMe = async () => {

        try {
            const response = await api.get(
                "/users/me"
            );

            setUser(response.data);
        } catch{
            alert("Unauthorized")
        }
    }

    const fetchOrder = async () => {
        try {
            setLoading(true);
            const response = await api.get(
              "/orders"  
            );

            setOrders(response.data);
        } catch {
            console.log("fetch orders failed");
        } finally{
            setLoading(false);
        }
    }

    const createOrder = async () => {
        try {
            await api.post(
                "/orders",
                {
                    amount: Number(amount),
                }
            );

            setAmount("");

            fetchOrder();

        } catch {
            alert("create order failed");
        }
    }

    const handlePayment = async (
        orderId: number
    ) => {
        try{
            const response = await api.post<PaymentResponse>(
                "/payments/create",
                {
                    order_id: orderId,
                }
            )

            alert(
                `Transaction: ${response.data.transaction_id}`
            )
        } catch {
            

            alert("payment failed");
        }
    }

    return (

    <div className="min-h-screen bg-black-100 p-10">

      <div className="mx-auto max-w-5xl">

        <h1 className="mb-8 text-4xl font-bold">
          Payment Dashboard
        </h1>

        <div className="mb-8 rounded-2xl bg-white p-6 shadow">

          <h2 className="mb-4 text-2xl font-semibold text-black">
            Current User
          </h2>

          <p className="text-black">ID: {user?.id}</p>

          <p className="text-black">Email: {user?.email}</p>

        </div>

        <div className="mb-8 rounded-2xl bg-white p-6 shadow">

          <h2 className="mb-4 text-2xl font-semibold text-black">
            Create Order
          </h2>

          <div className="flex gap-4">

            <input
              type="number"
              placeholder="Amount"
              value={amount}
              onChange={(e) =>
                setAmount(e.target.value)
              }
              className="flex-1 rounded border p-3 text-black"
            />

            <button
              onClick={createOrder}
              className="rounded bg-black px-6 text-white"
            >
              Create
            </button>

          </div>

        </div>

        <div className="rounded-2xl bg-white p-6 shadow">

          <h2 className="mb-6 text-2xl font-semibold text-black">
            Orders
          </h2>
          {
            loading && (
                <p className="mb-4 text-sm text-gray-500">
                    refreshing...
                </p>
            )
          }

          <div className="space-y-4">

            {orders.map((order) => (

              <div
                key={order.id}
                className="flex items-center justify-between rounded-xl border p-4"
              >

                <div>

                  <p className="font-semibold text-black">
                    {order.order_no}
                  </p>

                  <p className="text-black fon">
                    Amount: <span className="font-bold"> ฿{order.amount}</span>
                  </p>

                </div>

                <div>

                  {order.status === "PAID" ? (

                    <span className="rounded-full
                    bg-green-100
                    px-4
                    py-1
                    text-sm
                    font-medium
                    text-green-700">
                      PAID
                    </span>

                  ) : (

                    <span className="rounded-full
                    bg-yellow-100
                    px-4
                    py-1
                    text-sm
                    font-medium
                    text-yellow-700">
                      PENDING
                    </span>
                  )}
                  
                  {
                    order.status !== "PAID" && (
                        <button
                            onClick={() =>
                                handlePayment(order.id)
                            }
                            className="ml-4 rounded bg-blue-600 px-4 py-2 text-sm text-white"
                        >
                            Pay Now
                        </button>
                    )
                  }

                </div>

              </div>
            ))}

          </div>

        </div>

      </div>

    </div>
  );
}