import "@fontsource-variable/outfit";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("Missing app container");
mount(App, { target });
