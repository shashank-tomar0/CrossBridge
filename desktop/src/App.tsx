import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/api/dialog";
import "./App.css";

interface Device {
  id: string;
  name: string;
  platform: string;
  address: string;
  fingerprint: string;
}

interface Transfer {
  id: string;
  filename: string;
  size: number;
  status: "pending" | "in_progress" | "completed" | "failed";
  progress: number;
  to_device: string;
  timestamp: number;
}

function App() {
  const [devices, setDevices] = useState<Device[]>([
    { id: "1", name: "My Android", platform: "android", address: "192.168.1.105:53315", fingerprint: "a1b2c3d4" },
    { id: "2", name: "MacBook Pro", platform: "macos", address: "192.168.1.102:53315", fingerprint: "e5f6g7h8" },
  ]);
  const [transfers, setTransfers] = useState<Transfer[]>([]);
  const [selectedDevice, setSelectedDevice] = useState<Device | null>(null);
  const [isScanning, setIsScanning] = useState(false);
  const [dragActive, setDragActive] = useState(false);
  const [deviceFingerprint, setDeviceFingerprint] = useState("");
  const [showQR, setShowQR] = useState(false);

  useEffect(() => {
    // Get device fingerprint on mount
    invoke("get_device_fingerprint")
      .then((fp: any) => setDeviceFingerprint(fp))
      .catch(console.error);
  }, []);

  const startDiscovery = useCallback(async () => {
    setIsScanning(true);
    try {
      await invoke("start_discovery");
      setTimeout(() => setIsScanning(false), 3000);
    } catch (err) {
      console.error("Discovery error:", err);
      setIsScanning(false);
    }
  }, []);

  const handleDrag = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.type === "dragenter" || e.type === "dragover") {
      setDragActive(true);
    } else {
      setDragActive(false);
    }
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragActive(false);

    if (e.dataTransfer.files && e.dataTransfer.files[0]) {
      sendFile(e.dataTransfer.files[0].path);
    }
  };

  const selectFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "All Files", extensions: ["*"] }],
      });
      if (selected && !Array.isArray(selected)) {
        sendFile(selected as string);
      }
    } catch (err) {
      console.error("File selection error:", err);
    }
  };

  const sendFile = async (file: string) => {
    if (!selectedDevice) return;

    const newTransfer: Transfer = {
      id: Math.random().toString(36).substr(2, 9),
      filename: file.split(/[\\\\/]/).pop() || "unknown",
      size: 0,
      status: "in_progress",
      progress: 0,
      to_device: selectedDevice.name,
      timestamp: Date.now(),
    };

    setTransfers(prev => [newTransfer, ...prev]);

    // Simulate transfer progress
    const progressInterval = setInterval(() => {
      setTransfers(prev =>
        prev.map(t =>
          t.id === newTransfer.id
            ? { ...t, progress: Math.min(t.progress + 10, 90) }
            : t
        )
      );
    }, 500);

    try {
      await invoke("send_file", {
        filePath: file,
        deviceId: selectedDevice.id,
        deviceAddress: selectedDevice.address,
      });

      clearInterval(progressInterval);
      setTransfers(prev =>
        prev.map(t =>
          t.id === newTransfer.id
            ? { ...t, status: "completed", progress: 100 }
            : t
        )
      );
    } catch (err) {
      clearInterval(progressInterval);
      console.error("Transfer error:", err);
      setTransfers(prev =>
        prev.map(t =>
          t.id === newTransfer.id
            ? { ...t, status: "failed" }
            : t
        )
      );
    }
  };

  useEffect(() => {
    const unlisten = listen<Device>("device-discovered", (event) => {
      setDevices(prev => {
        if (prev.find(d => d.id === event.payload.id)) return prev;
        return [...prev, event.payload];
      });
    });

    return () => {
      unlisten.then(f => f());
    };
  }, []);

  return (
    <div className="app">
      <header className="app-header">
        <h1>CrossBridge</h1>
        <p className="subtitle">Secure P2P file sharing</p>
        {deviceFingerprint && (
          <p className="fingerprint">Device: {deviceFingerprint.substr(0, 8)}...</p>
        )}
      </header>

      <main className="app-main">
        <div className="left-panel">
          <div className="panel-header">
            <h2>Devices</h2>
            <button onClick={startDiscovery} disabled={isScanning} className="scan-btn">
              {isScanning ? "Scanning..." : "Scan"}
            </button>
          </div>

          <div className="devices-list">
            {devices.map(device => (
              <div
                key={device.id}
                className={`device-card ${selectedDevice?.id === device.id ? 'selected' : ''}`}
                onClick={() => setSelectedDevice(device)}
              >
                <div className="device-icon">
                  {device.platform === 'android' ? '📱' : '💻'}
                </div>
                <div className="device-info">
                  <div className="device-name">{device.name}</div>
                  <div className="device-meta">
                    {device.platform} • {device.fingerprint}
                  </div>
                </div>
                <div className={`status-indicator ${device.id === '1' ? 'online' : 'offline'}`} />
              </div>
            ))}
          </div>

          <div className="panel-footer">
            <button onClick={() => setShowQR(!showQR)} className="qr-btn">
              {showQR ? "Hide QR" : "Show QR"}
            </button>
            {showQR && (
              <div className="qr-code">
                <p>Scan to pair:</p>
                <div className="qr-placeholder">
                  {deviceFingerprint}
                </div>
              </div>
            )}
          </div>
        </div>

        <div className="right-panel">
          {selectedDevice ? (
            <div className="transfer-area">
              <h3>Send to {selectedDevice.name}</h3>

              <div
                className={`drop-zone ${dragActive ? 'active' : ''}`}
                onDragEnter={handleDrag}
                onDragLeave={handleDrag}
                onDragOver={handleDrag}
                onDrop={handleDrop}
              >
                <div className="drop-icon">📁</div>
                <p>Drop files here or <button onClick={selectFile}>browse</button></p>
                <p className="hint">Maximum file size: 1GB</p>
              </div>

              {transfers.length > 0 && (
                <div className="transfers-section">
                  <h4>Recent Transfers</h4>
                  {transfers.map(transfer => (
                    <div key={transfer.id} className={`transfer-item ${transfer.status}`}>
                      <div className="transfer-info">
                        <span className="filename">{transfer.filename}</span>
                        <span className="to">→ {transfer.to_device}</span>
                      </div>
                      <div className="transfer-status">
                        {transfer.status === 'in_progress' && '⏳'}
                        {transfer.status === 'completed' && '✅'}
                        {transfer.status === 'failed' && '❌'}
                      </div>
                      {transfer.status === 'in_progress' && (
                        <div className="progress-bar">
                          <div className="progress" style={{ width: `${transfer.progress}%` }} />
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </div>
          ) : (
            <div className="empty-state">
              <div className="empty-icon">🌐</div>
              <h3>No device selected</h3>
              <p>Select a device from the list to start sharing files</p>
              <button onClick={startDiscovery} className="scan-btn">
                Scan for Devices
              </button>
            </div>
          )}
        </div>
      </main>
    </div>
  );
}

export default App;