import { useState, useEffect, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface Voice {
  Name: string;
  ShortName: string;
  Gender: string;
  Locale: string;
}

function App() {
  const [voices, setVoices] = useState<Voice[]>([]);
  const [devices, setDevices] = useState<Record<string, string>>({});
  
  const [selectedLang, setSelectedLang] = useState<string>("");
  const [selectedVoice, setSelectedVoice] = useState<string>("");
  const [speaker1, setSpeaker1] = useState<string>("none");
  const [speaker2, setSpeaker2] = useState<string>("none");
  
  const [pitch, setPitch] = useState<number>(0);
  const [rate, setRate] = useState<number>(0);
  const [volume, setVolume] = useState<number>(0);
  
  const [text, setText] = useState<string>("");
  const [sendOsc, setSendOsc] = useState<boolean>(true);
  
  const [isGenerating, setIsGenerating] = useState<boolean>(false);

  useEffect(() => {
    // Fetch voices
    invoke<Voice[]>("fetch_voices")
      .then((data) => {
        setVoices(data);
        const uniqueLocales = Array.from(new Set(data.map((v) => v.Locale))).sort();
        if (uniqueLocales.length > 0) {
          const defaultLang = uniqueLocales.includes("zh-CN") ? "zh-CN" : uniqueLocales[0];
          setSelectedLang(defaultLang);
        }
      })
      .catch((e) => console.error("Failed to fetch voices:", e));

    // Fetch devices
    invoke<Record<string, string>>("fetch_audio_devices")
      .then((data) => {
        setDevices(data);
        // Get default device index
        invoke<number | null>("get_default_device")
          .then((defaultIndex) => {
            if (defaultIndex !== null && data[defaultIndex] !== undefined) {
              setSpeaker1(defaultIndex.toString());
            } else {
              // Fallback to first available device
              const ids = Object.keys(data);
              if (ids.length > 0) {
                setSpeaker1(ids[0]);
              }
            }
          })
          .catch((e) => {
            console.error("Failed to get default device:", e);
            // Fallback to first available device
            const ids = Object.keys(data);
            if (ids.length > 0) {
              setSpeaker1(ids[0]);
            }
          });
      })
      .catch((e) => console.error("Failed to fetch devices:", e));
  }, []);

  const languages = useMemo(() => {
    return Array.from(new Set(voices.map(v => v.Locale))).sort();
  }, [voices]);

  const filteredVoices = useMemo(() => {
    return voices.filter(v => v.Locale === selectedLang);
  }, [voices, selectedLang]);

  useEffect(() => {
    if (filteredVoices.length > 0 && !filteredVoices.find(v => v.ShortName === selectedVoice)) {
      setSelectedVoice(filteredVoices[0].ShortName);
    }
  }, [filteredVoices, selectedVoice]);

  const handleGenerate = async () => {
    if (!text.trim()) {
      alert("请输入您想要转换的文字");
      return;
    }
    if (!selectedVoice) {
      alert("请选择发音人");
      return;
    }

    setIsGenerating(true);
    try {
      const parsedSpeaker1 = speaker1 === "none" ? null : parseInt(speaker1);
      const parsedSpeaker2 = speaker2 === "none" ? null : parseInt(speaker2);

      await invoke("generate_and_play", {
        text,
        voice: selectedVoice,
        rate,
        pitch,
        volume,
        speaker1: parsedSpeaker1,
        speaker2: parsedSpeaker2,
        sendOsc,
      });
    } catch (e) {
      alert(`Error: ${e}`);
    } finally {
      setIsGenerating(false);
    }
  };

  return (
    <div className="container">
      
      <div className="row">
        {/* Left Column */}
        <div className="column glass-card">
          <label className="control-label" style={{fontSize: "1.1em", color: "inherit"}}>语音设置</label>
          
          <div style={{ display: 'flex', gap: '8px' }}>
            <div style={{ flex: 1 }}>
              <label className="sub-label">语言/地区</label>
              <select value={selectedLang} onChange={(e) => setSelectedLang(e.target.value)}>
                {languages.map(lang => <option key={lang} value={lang}>{lang}</option>)}
              </select>
            </div>
            
            <div style={{ flex: 1.5 }}>
              <label className="sub-label">发音人/音色</label>
              <select value={selectedVoice} onChange={(e) => setSelectedVoice(e.target.value)}>
                {filteredVoices.map(v => (
                  <option key={v.ShortName} value={v.ShortName}>
                    {v.ShortName} ({v.Gender})
                  </option>
                ))}
              </select>
            </div>
          </div>

          <div style={{marginTop: "8px"}}>
            <label className="sub-label"><span>音调 (Pitch)</span> <span>{pitch > 0 ? `+${pitch}` : pitch}Hz</span></label>
            <input type="range" min="-50" max="50" value={pitch} onChange={(e) => setPitch(parseInt(e.target.value))} />
          </div>

          <div>
            <label className="sub-label"><span>语速 (Rate)</span> <span>{rate > 0 ? `+${rate}` : rate}%</span></label>
            <input type="range" min="-50" max="50" value={rate} onChange={(e) => setRate(parseInt(e.target.value))} />
          </div>

          <div>
            <label className="sub-label"><span>音量 (Volume)</span> <span>{volume > 0 ? `+${volume}` : volume}%</span></label>
            <input type="range" min="-50" max="50" value={volume} onChange={(e) => setVolume(parseInt(e.target.value))} />
          </div>

          <div style={{marginTop: "8px"}}>
            <label className="sub-label">输出设备</label>
            <select value={speaker1} onChange={(e) => setSpeaker1(e.target.value)} style={{marginBottom: "4px"}}>
              <option value="none">None</option>
              {Object.entries(devices).map(([id, name]) => (
                <option key={id} value={id}>{name}</option>
              ))}
            </select>
            <select value={speaker2} onChange={(e) => setSpeaker2(e.target.value)}>
              <option value="none">None</option>
              {Object.entries(devices).map(([id, name]) => (
                <option key={id} value={id}>{name}</option>
              ))}
            </select>
          </div>
        </div>

        {/* Right Column */}
        <div className="column glass-card">
          <label className="control-label" style={{fontSize: "1.1em", color: "inherit"}}>文本与生成</label>
          <textarea 
            placeholder="在此处输入您想要转换的文字..." 
            value={text} 
            onChange={(e) => setText(e.target.value)}
          />
          
          <div className="checkbox-group">
            <input 
              type="checkbox" 
              id="osc" 
              checked={sendOsc} 
              onChange={(e) => setSendOsc(e.target.checked)} 
              style={{accentColor: "#bb86fc"}}
            />
            <label htmlFor="osc" className="sub-label" style={{fontSize: "0.9rem", color: "#e0e0e0"}}>同时输出 VRChat 聊天气泡</label>
          </div>

          <button onClick={handleGenerate} disabled={isGenerating}>
            {isGenerating ? "生成中或播放中..." : "生成 & 播放"}
          </button>
        </div>
      </div>
    </div>
  );
}

export default App;
