"use client";

import { cache, useState } from "react";

import { useRouter } from "next/navigation";

import api from "@/services/api";

export default function LoginPage() {
    const router = useRouter();
    const [email, setEmail] = useState("");
    const [password, setPassword] = useState("");

    const handleLogin = async () => {
        try {

            const response = await api.post(
                "/auth/login",
                {
                    email,
                    password,
                }
            );

            console.log(response);
            
            localStorage.setItem(
                "access_token",
                response.data
            )

            router.push("/dashboard");
        } catch {
            alert("login failed");
        }
    };

    return (

        <div className="flex min-h-screen items-center justify-center">

            <div className="w-[350px] rounded-2xl border p-6">

                <h1 className="mb-6 text-2xl font-bold">
                Login
                </h1>

                <input
                className="mb-4 w-full border p-3"
                placeholder="email"
                value={email}
                onChange={(e) =>
                    setEmail(e.target.value)
                }
                />

                <input
                type="password"
                className="mb-4 w-full border p-3"
                placeholder="password"
                value={password}
                onChange={(e) =>
                    setPassword(e.target.value)
                }
                />

                <button
                onClick={handleLogin}
                className="w-full rounded bg-black p-3 text-white"
                >
                Login
                </button>

            </div>

        </div>
    );
}