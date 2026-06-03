import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "SentryPQ × Arbitrum | Post-Quantum Smart Wallet on Arbitrum L2",
  description: "The first post-quantum ERC-4337 Account Abstraction wallet on Arbitrum. Secured by NIST-standard ML-DSA-65 (FIPS 204) lattice-based cryptography, compiled to WebAssembly from pure Rust. Open-source public good.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className="h-full">
      <head>
        <link rel="preconnect" href="https://fonts.googleapis.com" />
        <link rel="preconnect" href="https://fonts.gstatic.com" crossOrigin="anonymous" />
        <link href="https://fonts.googleapis.com/css2?family=Outfit:wght@300;400;500;600;700;800&display=swap" rel="stylesheet" />
      </head>
      <body className={`${geistSans.variable} ${geistMono.variable} min-h-full flex flex-col bg-[#080810] text-[#f4f4f7] antialiased`}>
        {children}
      </body>
    </html>
  );
}
