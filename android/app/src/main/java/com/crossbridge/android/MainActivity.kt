package com.crossbridge.android

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.crossbridge.android.ui.theme.CrossBridgeTheme
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        handleIncomingShare(intent)

        setContent {
            CrossBridgeTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    CrossBridgeApp()
                }
            }
        }
    }

    private fun handleIncomingShare(intent: Intent?) {
        when (intent?.action) {
            Intent.ACTION_SEND -> {
                intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)?.let { uri ->
                    // Handle shared file
                }
            }
        }
    }
}

data class Device(
    val id: String,
    val name: String,
    val platform: String,
    val address: String,
    val fingerprint: String
)

data class Transfer(
    val id: String,
    val filename: String,
    val status: String,
    val progress: Int,
    val toDevice: String,
    val timestamp: Long
)

@Composable
fun CrossBridgeApp() {
    var devices by remember { mutableStateOf(listOf(
        Device("1", "My PC", "windows", "192.168.1.100:53315", "f8e7d6c5"),
        Device("2", "MacBook Pro", "macos", "192.168.1.102:53315", "b4a3c2d1")
    )) }
    var selectedDevice by remember { mutableStateOf<Device?>(null) }
    var transfers by remember { mutableStateOf(listOf<Transfer>()) }
    var isScanning by remember { mutableStateOf(false) }
    var showQR by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()

    fun scanDevices() {
        isScanning = true
        scope.launch {
            delay(3000)
            isScanning = false
        }
    }

    Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
        // Header
        Text(
            text = "CrossBridge",
            style = MaterialTheme.typography.headlineLarge,
            modifier = Modifier.padding(bottom = 4.dp)
        )
        Text(
            text = "Secure P2P file sharing",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(bottom = 16.dp)
        )

        Row(
            modifier = Modifier.fillMaxWidth().padding(bottom = 16.dp),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Button(onClick = { scanDevices() }) {
                Text(if (isScanning) "Scanning..." else "Scan")
            }
            Button(onClick = { showQR = !showQR }) {
                Text(if (showQR) "Hide QR" else "Show QR")
            }
        }

        if (showQR) {
            Card(modifier = Modifier.fillMaxWidth().padding(bottom = 16.dp)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text("Scan to pair:", style = MaterialTheme.typography.titleMedium)
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(200.dp)
                            .padding(top = 8.dp),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            "Device ID:\nF8E7D6C5B4A3",
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.padding(16.dp)
                        )
                    }
                }
            }
        }

        Card(modifier = Modifier.fillMaxWidth().weight(1f)) {
            Column(modifier = Modifier.padding(16.dp)) {
                Text(
                    "Discovered Devices",
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(bottom = 8.dp)
                )

                if (devices.isEmpty()) {
                    Text(
                        "No devices found. Tap Scan to discover.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                } else {
                    LazyColumn {
                        items(devices) { device ->
                            DeviceCard(
                                device = device,
                                isSelected = selectedDevice?.id == device.id,
                                onClick = { selectedDevice = device }
                            )
                        }
                    }
                }

                if (transfers.isNotEmpty()) {
                    Text(
                        "Recent Transfers",
                        style = MaterialTheme.typography.titleMedium,
                        modifier = Modifier.padding(top = 16.dp, bottom = 8.dp)
                    )
                    transfers.take(3).forEach { transfer ->
                        TransferItem(transfer = transfer)
                    }
                }
            }
        }

        selectedDevice?.let { device ->
            Card(modifier = Modifier.fillMaxWidth().padding(top = 16.dp)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text("Send to ${device.name}", style = MaterialTheme.typography.titleMedium)
                    Spacer(modifier = Modifier.height(8.dp))
                    Button(
                        onClick = { /* Open file picker */ },
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Text("Select File to Send")
                    }
                }
            }
        }
    }
}

@Composable
fun DeviceCard(device: Device, isSelected: Boolean, onClick: () -> Unit) {
    Card(
        onClick = onClick,
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        colors = CardDefaults.cardColors(
            containerColor = if (isSelected) {
                MaterialTheme.colorScheme.primaryContainer
            } else {
                MaterialTheme.colorScheme.surface
            }
        )
    ) {
        Row(
            modifier = Modifier.padding(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = if (device.platform == "android") "�DCF1" else "�DCBB",
                style = MaterialTheme.typography.headlineMedium,
                modifier = Modifier.padding(end = 12.dp)
            )
            Column(modifier = Modifier.weight(1f)) {
                Text(text = device.name, style = MaterialTheme.typography.bodyLarge)
                Text(
                    text = "${device.platform} • ${device.fingerprint}",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Box(
                modifier = Modifier
                    .size(8.dp)
                    .padding(2.dp),
                contentAlignment = Alignment.Center
            ) {
                Badge(containerColor = MaterialTheme.colorScheme.primary)
            }
        }
    }
}

@Composable
fun TransferItem(transfer: Transfer) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = transfer.filename, style = MaterialTheme.typography.bodyMedium)
            Text(
                text = "→ ${transfer.toDevice}",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        when (transfer.status) {
            "in_progress" -> CircularProgressIndicator(modifier = Modifier.size(24.dp))
            "completed" -> Text("✅", style = MaterialTheme.typography.bodyLarge)
            "failed" -> Text("❌", style = MaterialTheme.typography.bodyLarge)
            else -> Text("⏳", style = MaterialTheme.typography.bodyLarge)
        }
    }
}