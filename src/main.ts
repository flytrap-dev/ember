import "@fontsource-variable/outfit";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { applyMotion } from "./lib/motion.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("Missing app container");
applyMotion();
mount(App, { target });
