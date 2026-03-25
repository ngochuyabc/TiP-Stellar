"use client";

import { useState } from "react";

export default function Home() {
  const [wallet, setWallet] = useState("🔌 Chưa kết nối ví");
  const [result, setResult] = useState("Transaction hash sẽ hiển thị tại đây...");

  const connectWallet = () => {
    setWallet("✅ Ví đã kết nối: GXXXX...1234");
  };

  const sendTip = () => {
    const fakeHash = "TX_" + Math.random().toString(36).substring(2, 12);
    setResult("✅ Thành công! Hash: " + fakeHash);
  };

  return (
    <div style={{ background: "#0f172a", minHeight: "100vh", color: "white" }}>
      
      {/* Header */}
      <div style={{
        display: "flex",
        justifyContent: "space-between",
        padding: "20px",
        background: "#020617"
      }}>
        <h2>💸 Stellar TipBox</h2>
        <button onClick={connectWallet}>Kết nối Ví</button>
      </div>

      {/* Main */}
      <div style={{
        display: "flex",
        justifyContent: "center",
        marginTop: "50px"
      }}>
        <div style={{
          background: "#020617",
          padding: "20px",
          borderRadius: "10px",
          width: "400px"
        }}>

          <h3>Gửi Tip</h3>

          <input placeholder="Địa chỉ ví" style={{ width: "100%", margin: "10px 0" }} />
          <input placeholder="Số tiền" style={{ width: "100%", margin: "10px 0" }} />

          <button onClick={sendTip} style={{ width: "100%" }}>
            Gửi Tip
          </button>

          <div style={{ marginTop: "10px" }}>{wallet}</div>
          <div style={{ marginTop: "10px" }}>{result}</div>

        </div>
      </div>
    </div>
  );
}