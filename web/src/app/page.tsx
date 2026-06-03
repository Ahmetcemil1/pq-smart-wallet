"use client";

import dynamic from "next/dynamic";
import { RefreshCw } from "lucide-react";

// Dynamically import the WalletDashboard with SSR disabled.
const WalletDashboard = dynamic(
  () => import("@/components/WalletDashboard"),
  { 
    ssr: false,
    loading: () => (
      <div className="flex-grow flex flex-col justify-center items-center min-h-screen bg-[#080810] text-[#f4f4f7]">
        <RefreshCw className="w-10 h-10 text-[#00d2ff] animate-spin mb-4" />
        <p className="text-xs font-semibold uppercase tracking-widest text-[#00d2ff] animate-pulse">
          Preparing Quantum Security Module...
        </p>
      </div>
    )
  }
);

export default function Home() {
  return <WalletDashboard />;
}
