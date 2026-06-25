"use client"

import { useEffect, useState } from "react"

import api from "@/services/api";

export default function DashboardPage(){

    const [user, setUser] = useState<any>();
    useEffect(() => {
        fetchMe();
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

    return (

        <div className="p-10">

        <h1 className="mb-4 text-3xl font-bold">
            Dashboard
        </h1>

        <div className="rounded-xl border p-6">

            <p>User ID: {user?.id}</p>

            <p>Email: {user?.email}</p>

        </div>

        </div>
    );
}