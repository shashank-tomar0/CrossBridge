// API wrapper with enhanced mock implementations for demo purposes
let tauriApi: any;
let tauriEvent: any;
let tauriDialog: any;
let initialized = false;

// Mock state for demo
const mockState = {
  devices: [
    { id: "android-1", name: "Pixel 7 Pro", platform: "android", address: "192.168.1.105:53315", fingerprint: "a1b2c3d4e5f6a7b8", lastSeen: Date.now() },
    { id: "mac-1", name: "MacBook Pro", platform: "macos", address: "192.168.1.102:53315", fingerprint: "e5f6g7h8i9j0k1l2", lastSeen: Date.now() },
    { id: "windows-1", name: "Windows PC", platform: "windows", address: "192.168.1.103:53315", fingerprint: "m3n4o5p6q7r8s9t0", lastSeen: Date.now() }
  ],
  transfers: [] as Array<{id: string; filename: string; size: number; status: "pending" | "in_progress" | "completed" | "failed"; progress: number; to_device: string; timestamp: number}>,
  isDiscovering: false,
  discoveryTimeout: null as NodeJS.Timeout | null
};

async function initTauri() {
  if (initialized) return;
  if (typeof window !== 'undefined' && (window as any).__TAURI__) {
    try {
      tauriApi = await import('@tauri-apps/api/tauri');
      tauriEvent = await import('@tauri-apps/api/event');
      tauriDialog = await import('@tauri-apps/api/dialog');
    } catch (_e) {
      // Not available
    }
  }
  initialized = true;
}

export async function invoke<T = any>(cmd: string, args?: Record<string, any>): Promise<T> {
  await initTauri();
  if (tauriApi?.invoke) {
    return tauriApi.invoke(cmd, args);
  }

  // Enhanced mock responses for demo
  switch (cmd) {
    case 'get_device_fingerprint':
      // Return a consistent fingerprint for this "device"
      return 'a1b2c3d4e5f6a7b8' as T;
      
    case 'generate_qr_data':
      // Generate QR code data for pairing
      const qrData = {
        fingerprint: 'a1b2c3d4e5f6a7b8',
        name: 'CrossBridge Desktop',
        timestamp: Date.now(),
        version: '0.1.0'
      };
      return JSON.stringify(qrData) as T;
      
    case 'get_discovered_devices':
      // Return simulated discovered devices (excluding self)
      const selfFingerprint = 'a1b2c3d4e5f6a7b8';
      return mockState.devices
        .filter(device => device.fingerprint !== selfFingerprint)
        .map(device => ({ 
          id: device.id, 
          name: device.name, 
          platform: device.platform, 
          address: device.address, 
          fingerprint: device.fingerprint 
        })) as T;
        
    case 'start_discovery':
      // Start simulated discovery
      if (mockState.discoveryTimeout) {
        clearTimeout(mockState.discoveryTimeout);
      }
      
      mockState.isDiscovering = true;
      
      // Simulate finding devices over time
      mockState.discoveryTimeout = setTimeout(() => {
        mockState.isDiscovering = false;
        // In a real app, this would trigger an event listener
      }, 5000);
      
      return undefined as T;
      
    case 'send_file':
      // Simulate file transfer
      if (args?.filePath && args?.deviceId) {
        const device = mockState.devices.find(d => d.id === args.deviceId);
        const filename = args.filePath.split(/[\/]/).pop() || "unknown_file";
        
        // Add transfer to queue
        const transferId = Math.random().toString(36).substr(2, 9);
        const newTransfer = {
          id: transferId,
          filename,
          size: Math.floor(Math.random() * 5000000) + 1000000, // Random size 1-6MB
          status: "pending" as const,
          progress: 0,
          to_device: device ? device.name : "Unknown Device",
          timestamp: Date.now()
        };
        
        mockState.transports = [...mockState.transfers, newTransfer];
        
        // Simulate transfer progress
        const progressInterval = setInterval(() => {
          const transferIndex = mockState.transfers.findIndex(t => t.id === transferId);
          if (transferIndex >= 0) {
            const transfer = mockState.transfers[transferIndex];
            if (transfer.status === "in_progress") {
              transfer.progress = Math.min(transfer.progress + Math.random() * 15, 95);
              
              // Complete transfer after reaching 95%
              if (transfer.progress >= 95) {
                transfer.status = "completed";
                transfer.progress = 100;
                clearInterval(progressInterval);
              }
            }
          }
        }, 800);
        
        // Start the transfer after a short delay
        setTimeout(() => {
          const transferIndex = mockState.transfers.findIndex(t => t.id === transferId);
          if (transferIndex >= 0) {
            mockState.transfers[transferIndex].status = "in_progress";
          }
        }, 1000);
        
        // Sometimes simulate failure
        setTimeout(() => {
          if (Math.random() < 0.1) { // 10% failure rate
            const transferIndex = mockState.transfers.findIndex(t => t.id === transferId);
            if (transferIndex >= 0 && mockState.transfers[transferIndex].status === "in_progress") {
              mockState.transfers[transferIndex].status = "failed";
              clearInterval(progressInterval);
            }
          }
        }, 3000 + Math.random() * 4000);
      }
      
      await new Promise(r => setTimeout(r, 500));
      return undefined as T;
      
    default:
      return undefined as T;
  }
}

export function listen<T = any>(event: string, handler: (event: { payload: T }) => void) {
  if (typeof window !== 'undefined' && (window as any).__TAURI__) {
    initTauri().then(() => {
      if (tauriEvent?.listen) {
        tauriEvent.listen(event, handler);
      }
    });
  }
  
  // For mock implementation, we return an unsubscribe function
  // In a real app, this would unsubscribe from the Tauri event
  return Promise.resolve(() => {
    // No-op for mock
  });
}

export async function open(options?: any): Promise<string | string[] | null> {
  await initTauri();
  if (tauriDialog?.open) {
    return tauriDialog.open(options);
  }
  
  // Enhanced fallback: trigger hidden file input
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = !!options?.multiple;
    input.accept = options?.accepts?.map((a: any) => a.extensions.join(',')).join(',') || '*';
    
    input.onchange = (e: any) => {
      const files = Array.from(e.target.files || []);
      if (files.length === 0) {
        resolve(null);
        return;
      }
      
      // Get file paths (in real Tauri app, this would be actual paths)
      // For demo, we'll use the file names or mock paths
      const filePaths = files.map((file: File) => 
        file.webkitRelativePath || file.name
      );
      
      resolve(options?.multiple ? filePaths : filePaths[0]);
    };
    
    input.click();
  });
}

// Helper function to get mock state (for debugging or direct access)
export const getMockState = () => ({ ...mockState });
export const resetMockState = () => {
  mockState.devices.forEach(device => {
    device.lastSeen = Date.now();
  });
  mockState.transfers = [];
};
