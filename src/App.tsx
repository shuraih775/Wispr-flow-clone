import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

function App() {
  const [text, setText] = useState("");

  useEffect(() => {
    listen<string>("transcript", e => {
      if (e.payload) setText(prev => prev + " " + e.payload);
    });
  }, []);

  return (
    <>
      <button onClick={() => invoke("start_transcription")}>
        Start
      </button>
      <pre>{text}</pre>
    </>
  );
}

export default App;