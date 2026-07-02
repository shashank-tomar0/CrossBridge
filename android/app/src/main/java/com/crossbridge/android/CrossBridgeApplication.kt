package com.crossbridge.android

import android.app.Application

class CrossBridgeApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        // Initialize shared Rust core here
    }
}