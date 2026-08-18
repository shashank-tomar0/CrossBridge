import { useState, useEffect, useCallback } from "react";
import { invoke, listen, open } from "./api";
import "./styles/App.css";

interface Device {
  id: string;
  name: string;
  platform: string;
  address: string;
  fingerprint: string;
  lastSeen: number;
}

interface Transfer {
  id: string;
  filename: string;
  size: number;
  status: "pending" | "in_progress" | "completed" | "failed";
  progress: number;
  to_device: string;
  from_device: string;
  timestamp: number;
}

function App() {
  const [devices, setDevices] = useState<Device[]>([
    {
      id: "1",
      name: "My Android",
      platform: "android",
      address: "192.168.1.105:53315",
      fingerprint: "a1b2c3d4e5f6a7b8",
      lastSeen: Date.now() - 30000 // Seen 30 seconds ago
    },
    {
      id: "2",
      name: "MacBook Pro",
      platform: "macos",
      address: "192.168.1.102:53315",
      fingerprint: "e5f6g7h8i9j0k1l2",
      lastSeen: Date.now() - 15000 // Seen 15 seconds ago
    },
    {
      id: "3",
      name: "Windows PC",
      platform: "windows",
      address: "192.168.1.103:53315",
      fingerprint: "m3n4o5p6q7r8s9t0",
      lastSeen: Date.now() - 90000 // Seen 90 seconds ago (appears offline)
    }
  ]);
  const [transfers, setTransfers] = useState<Transfer[]>([]);
  const [selectedDevice, setSelectedDevice] = useState<Device | null>(null);
  const [isScanning, setIsScanning] = useState(false);
  const [dragActive, setDragActive] = useState(false);
  const [deviceFingerprint, setDeviceFingerprint] = useState("");
  const [showQR, setShowQR] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  // Generate a random device fingerprint for this instance
  useEffect(() => {
    // Generate a consistent fingerprint based on timestamp or use a mock one
    const mockFingerprint = Math.random().toString(36).substring(2, 15) +
                           Math.random().toString(36).substring(2, 15);
    setDeviceFingerprint(mockFingerprint);

    // Update our own device in the list periodically
    const updateSelfDevice = () => {
      setDevices(prev => prev.map(device =>
        device.id === "self"
          ? { ...device, lastSeen: Date.now(), fingerprint: mockFingerprint }
          : device
      ));
    };

    // Add self device if not present
    if (!devices.some(d => d.id === "self")) {
      setDevices(prev => [
        ...prev,
        {
          id: "self",
          name: "This Device",
          platform: navigator.userAgent.includes("Windows") ? "windows" :
                   navigator.userAgent.includes("Mac") ? "macos" : "linux",
          address: "127.0.0.1:53315",
          fingerprint: mockFingerprint,
          lastSeen: Date.now()
        }
      ]);
    }

    const interval = setInterval(updateSelfDevice, 5000);
    return () => clearInterval(interval);
  }, [devices]);

  const startDiscovery = useCallback(async () => {
    setIsScanning(true);
    setStatusMessage("Discovering nearby devices...");

    try {
      await invoke("start_discovery");

      // Simulate discovering devices over time
      setTimeout(() => {
        setIsScanning(false);
        setStatusMessage("Discovery complete");

        // Occasionally add/remove devices to simulate network changes
        if (Math.random() > 0.7) {
          setDevices(prev => {
            const hasWindows = prev.some(d => d.platform === "windows" && d.id !== "self");
            if (!hasWindows && Math.random() > 0.5) {
              return [
                ...prev,
                {
                  id: `device-${Date.now()}`,
                  name: "New Device",
                  platform: "windows",
                  address: `192.168.1.${Math.floor(Math.random() * 254 + 1)}:53315`,
                  fingerprint: Math.random().toString(36).substring(2, 15),
                  lastSeen: Date.now()
                }
              ];
            }
            return prev;
          });
        }
      }, 2000 + Math.random() * 3000);

    } catch (err) {
      console.error("Discovery error:", err);
      setIsScanning(false);
      setStatusMessage("Discovery failed");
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
      setStatusMessage("File selection failed");
    }
  };

  const sendFile = async (file: string) => {
    if (!selectedDevice || selectedDevice.id === "self") {
      setStatusMessage("Cannot send to self");
      return;
    }

    // Check if device appears online (seen within last 60 seconds)
    const isOnline = Date.now() - selectedDevice.lastSeen < 60000;
    if (!isOnline) {
      setStatusMessage(`${selectedDevice.name} appears to be offline`);
      return;
    }

    const fileName = file.split(/[\\\/]/).pop() || "unknown";
    const fileSize = Math.floor(Math.random() * 1024 * 1024 * 5); // Random size up to 5MB

    const newTransfer: Transfer = {
      id: `transfer-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`,
      filename: fileName,
      size: fileSize,
      status: "in_progress",
      progress: 0,
      to_device: selectedDevice.name,
      from_device: "This Device",
      timestamp: Date.now()
    };

    setTransfers(prev => [newTransfer, ...prev]);
    setStatusMessage(`Sending ${fileName} to ${selectedDevice.name}...`);

    // Simulate transfer progress with variable speed
    const progressInterval = setInterval(() => {
      setTransfers(prev =>
        prev.map(t =>
          t.id === newTransfer.id
            ? {
                ...t,
                progress: Math.min(t.progress + Math.random() * 15, 95)
              }
            : t
        )
      );
    }, 300 + Math.random() * 200);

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
            ? {
                ...t,
                status: "completed",
                progress: 100
              }
            : t
        )
      );
      setStatusMessage(`Successfully sent ${fileName}`);

      // Update device last seen time
      setDevices(prev =>
        prev.map(device =>
          device.id === selectedDevice.id
            ? { ...device, lastSeen: Date.now() }
            : device
        )
      );

    } catch (err) {
      clearInterval(progressInterval);
      setTransfers(prev =>
        prev.map(t =>
          t.id === newTransfer.id
            ? {
                ...t,
                status: "failed"
              }
            : t
        )
      );
      setStatusMessage(`Failed to send ${fileName}`);
      console.error("Transfer error:", err);
    }
  };

  useEffect(() => {
    const unlisten = listen<Device>("device-discovered", (event) => {
      setDevices(prev => {
        // Check if device already exists
        const existingIndex = prev.findIndex(d => d.id === event.payload.id);
        if (existingIndex >= 0) {
          // Update existing device
          const newDevices = [...prev];
          newDevices[existingIndex] = {
            ...newDevices[existingIndex],
            ...event.payload,
            lastSeen: Date.now()
          };
          return newDevices;
        } else {
          // Add new device
          return [...prev, { ...event.payload, lastSeen: Date.now() }];
        }
      });
    });

    return () => {
      unlisten.then(f => f());
    };
  }, []);

  // Auto-clear status messages after 5 seconds
  useEffect(() => {
    if (statusMessage) {
      const timer = setTimeout(() => {
        setStatusMessage(null);
      }, 5000);
      return () => clearTimeout(timer);
    }
  }, [statusMessage]);

  // Format file size for display
  const formatFileSize = (bytes: number): string => {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const sizes = ['Bytes', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
  };

  // Get device status based on last seen time
  const getDeviceStatus = (device: Device): string => {
    const secondsAgo = (Date.now() - device.lastSeen) / 1000;
    if (secondsAgo < 30) return 'online';
    if (secondsAgo < 120) return 'away';
    return 'offline';
  };

  return (
    <div className="app">
      <header className="app-header">
        <h1>CrossBridge</h1>
        <p className="subtitle">Secure P2P file sharing</p>
        {deviceFingerprint && (
          <div className="fingerprint-info">
            <span>Your Device: </span>
            <code>{deviceFingerprint.substring(0, 8)}...</code>
          </div>
        )}
        {statusMessage && (
          <p className="status-message">{statusMessage}</p>
        )}
      </header>

      <main className="app-main">
        <div className="left-panel">
          <div className="panel-header">
            <h2>Devices (<span className="device-count">{devices.filter(d => d.id !== "self").length}</span>)</h>
            <div className="button-group">
              <button
                onClick={startDiscovery}
                disabled={isScanning}
                className="scan-btn"
              >
                {isScanning ? "Scanning..." : "Scan for Devices"}
              </button>
              <button
                onClick={() => setShowQR(!showQR)}
                className="qr-btn"
              >
                {showQR ? "Hide QR" : "Show QR Code"}
              }
            </div>
          </div>

          <div className="devices-list">
            {devices
              .filter(device => device.id !== "self") // Filter out self from main list
              .map(device => {
                const status = getDeviceStatus(device);
                const timeAgo = Math.floor((Date.now() - device.lastSeen) / 1000);
                const timeText =
                  timeAgo < 60
                    ? `${timeAgo}s ago`
                    : timeAgo < 3600
                    ? `${Math.floor(timeAgo / 60)}m ago`
                    : `${Math.floor(timeAgo / 3600)}h ago`;

                return (
                  <div
                    key={device.id}
                    className={`device-card ${selectedDevice?.id === device.id ? 'selected' : ''} ${status}`}
                    onClick={() => setSelectedDevice(device)}
                  >
                    <div className="device-icon">
                      {device.platform === 'android' ? '📱' :
                       device.platform === 'ios' ? '🍎' :
                       device.platform === 'windows' ? '💻' : '🖥️'}
                    </div>
                    <div className="device-info">
                      <div className="device-name">{device.name}</div>
                      <div className="device-meta">
                        <span>{device.platform}</span>
                        <span className="device-separator">•</span>
                        <span className="device-time">{timeText}</span>
                      </div>
                    </div>
                    <div
                      className={`status-indicator ${status}`}
                      title={status === 'online' ? 'Online' : status === 'away' ? 'Away' : 'Offline'}
                    />
                  </div>
                );
              })}
          </div>

          <div className="panel-footer">
            {showQR && (
              <div className="qr-code-section">
                <p>Scan to pair with mobile device:</p>
                <div className="qr-code">
                  <div className="qr-content">
                    {/* In a real app, this would be an actual QR code */}
                    <div className="qr-symbol">█ █ █</div>
                    <div className="qr-symbol">█   █</div>
                    <div className="qr-symbol">█ █ █</div>
                  </div>
                  <div className="qr-label">
                    {deviceFingerprint.substring(0, 8)}...
                  </div>
                </div>
                <p className="qr-help">
                  Use your mobile device's camera to scan this code
                </p>
              </div>
            )}
            {!showQR && (
              <button
                onClick={() => setShowQR(true)}
                className="qr-btn"
              >
                Show QR Code
              </button>
            )}
          </div>
        </div>

        <div className="right-panel">
          {selectedDevice && selectedDevice.id !== "self" ? (
            <div className="transfer-area">
              <div className="device-header">
                <div className="device-icon">
                  {selectedDevice.platform === 'android' ? '📱' :
                   selectedDevice.platform === 'ios' ? '🍎' :
                   selectedDevice.platform === 'windows' ? '💻' : '🖥️'}
                </div>
                <div>
                  <h3>Send to {selectedDevice.name}</h3>
                  <p className="device-status">
                    {getDeviceStatus(selectedDevice) === 'online'
                      ? 'Online • Ready to receive'
                      : 'Appears offline • May not receive files'}
                  </p>
                </div>
              </div>

              <div
                className={`drop-zone ${dragActive ? 'active' : ''}`}
                onDragEnter={handleDrag}
                onDragLeave={handleDrag}
                onDragOver={handleDrag}
                onDrop={handleDrop}
              >
                <div className="drop-icon">📁</div>
                <p>Drop files here or <button onClick={selectFile}>browse</button></p>
                <p className="hint">Maximum file size: 1GB • Supports all file types</p>
              </div>

              {transfers.length > 0 && (
                <div className="transfers-section">
                  <h4>Transfer History</h4>
                  <div className="transfer-list">
                    {transfers
                      .filter(t => t.to_device === selectedDevice.name || t.from_device === selectedDevice.name)
                      .slice(0, 8) // Show last 8 transfers
                      .map(transfer => {
                        const isOutbound = transfer.from_device === "This Device";
                        return (
                          <div
                            key={transfer.id}
                            className={`transfer-item ${transfer.status} ${isOutbound ? 'outbound' : 'inbound'}`}
                          >
                            <div className="transfer-info">
                              <div className="transfer-file-info">
                                <span className="transfer-file-name">{transfer.filename}</span>
                                <span className="transfer-file-size">{formatFileSize(transfer.size)}</span>
                              </div>
                              <div className="transfer-direction">
                                {isOutbound ? '→' : '←'}
                                <span className="transfer-device-name">
                                  {isOutbound ? transfer.to_device : transfer.from_device}
                                </span>
                              </div>
                            </div>
                            <div className="transfer-status">
                              {transfer.status === 'in_progress' && (
                                <div className="progress-bar">
                                  <div
                                    className="progress"
                                    style={{ width: `${transfer.progress}%` }}
                                  />
                                </div>
                              )}
                              {transfer.status === 'completed' && (
                                <span className="status-icon success">✓</span>
                                <span className="status-text">Completed</span>
                              )}
                              {transfer.status === 'failed' && (
                                <span className="status-icon error">✗</span>
                                <span className="status-text">Failed</span>
                              )}
                              {transfer.status === 'pending' && (
                                <span className="status-icon pending">⟳</span>
                                <span className="status-text">Pending</span>
                              )}
                            </div>
                            <div className="transfer-timestamp">
                              {new Date(transfer.timestamp).toLocaleTimeString()}
                            </div>
                          </div>
                        );
                      })}
                  </div>
                </div>
              )}
            </div>
          ) : (
            <div className="empty-state">
              <div className="empty-icon">🔍</div>
              <h3>Select a Device</h3>
              <p>Choose a device from the list to start sharing files</p>
              <p className="hint">
                Devices appear after scanning or when they're on the same network
              </p>
              <div className="action-buttons">
                <button onClick={startDiscovery} className="scan-btn">
                  Scan for Devices
                </button>
                <button
                  onClick={() => setShowQR(true)}
                  className="secondary-btn"
                >
                  Show My QR Code
                </button>
              </div>
            </div>
          )}
        </div>
      </main>
    </div>
  );
}

export default App;