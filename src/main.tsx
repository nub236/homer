import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import Pill from "./components/Pill";
import "./styles.css";

const isPill = new URLSearchParams(window.location.search).get("view") === "pill";
if (isPill) document.documentElement.classList.add("pill-page");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isPill ? <Pill /> : <App />}</React.StrictMode>,
);
