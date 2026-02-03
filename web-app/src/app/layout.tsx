import type { Metadata } from "next";
import { Inter, JetBrains_Mono } from "next/font/google";
import "./globals.css";

const inter = Inter({
  subsets: ["latin"],
  variable: "--font-inter",
});

const jetbrainsMono = JetBrains_Mono({
  subsets: ["latin"],
  variable: "--font-mono",
});

export const metadata: Metadata = {
  title: "Rustonomicon of Algorithms - Learn Rust Through DSA",
  description: "Master Rust programming through 100 Data Structures and Algorithms with interactive visualizations and step-by-step explanations.",
  keywords: ["Rust", "Algorithms", "Data Structures", "Programming", "DSA", "Learning"],
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className="dark">
      <body
        className={`${inter.variable} ${jetbrainsMono.variable} antialiased bg-[#0a0a0f] text-zinc-100`}
      >
        {children}
      </body>
    </html>
  );
}
