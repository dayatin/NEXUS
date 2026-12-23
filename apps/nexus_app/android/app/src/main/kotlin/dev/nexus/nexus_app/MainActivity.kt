package dev.nexus.nexus_app

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.io.FileOutputStream
import java.util.concurrent.Executors

class MainActivity : FlutterActivity() {
    companion object {
        private const val CHANNEL = "dev.nexus.nexus_app/platform"
        private const val REQ_MEDIA_PERMS = 4091
    }

    private var pendingPermResult: MethodChannel.Result? = null
    private val thumbExecutor = Executors.newFixedThreadPool(2)
    private val mainHandler = Handler(Looper.getMainLooper())

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, CHANNEL)
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "getAppDataDir" -> {
                        result.success(applicationContext.filesDir.absolutePath)
                    }
                    "getVideoThumbnail" -> {
                        val sourcePath = call.argument<String>("sourcePath")
                        val cachePath = call.argument<String>("cachePath")
                        val maxPx = (call.argument<Int>("maxPx") ?: 320).coerceIn(64, 1024)
                        if (sourcePath.isNullOrBlank() || cachePath.isNullOrBlank()) {
                            result.success(false)
                            return@setMethodCallHandler
                        }
                        thumbExecutor.execute {
                            val ok = extractVideoThumbnailPng(sourcePath, cachePath, maxPx)
                            mainHandler.post { result.success(ok) }
                        }
                    }
                    "ensureStoragePermissions" -> {
                        val perms = requiredMediaPermissions()
                        val missing = perms.filter {
                            ContextCompat.checkSelfPermission(this, it) !=
                                PackageManager.PERMISSION_GRANTED
                        }
                        if (missing.isEmpty()) {
                            result.success(true)
                        } else if (pendingPermResult != null) {
                            result.success(false)
                        } else {
                            pendingPermResult = result
                            ActivityCompat.requestPermissions(
                                this,
                                missing.toTypedArray(),
                                REQ_MEDIA_PERMS,
                            )
                        }
                    }
                    else -> result.notImplemented()
                }
            }
    }

    private fun requiredMediaPermissions(): Array<String> {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            arrayOf(
                Manifest.permission.READ_MEDIA_IMAGES,
                Manifest.permission.READ_MEDIA_VIDEO,
                Manifest.permission.READ_MEDIA_AUDIO,
            )
        } else {
            arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE)
        }
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_MEDIA_PERMS) {
            val allGranted = grantResults.isNotEmpty() &&
                grantResults.all { it == PackageManager.PERMISSION_GRANTED }
            pendingPermResult?.success(allGranted)
            pendingPermResult = null
        }
    }

    override fun onDestroy() {
        thumbExecutor.shutdownNow()
        super.onDestroy()
    }

    private fun extractVideoThumbnailPng(
        sourcePath: String,
        cachePath: String,
        maxPx: Int,
    ): Boolean {
        val outFile = File(cachePath)
        if (outFile.isFile && outFile.length() > 16L) {
            return true
        }
        val retriever = MediaMetadataRetriever()
        return try {
            retriever.setDataSource(sourcePath)
            val frame = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
                retriever.getScaledFrameAtTime(
                    1_000_000L,
                    MediaMetadataRetriever.OPTION_CLOSEST_SYNC,
                    maxPx,
                    maxPx,
                )
            } else {
                retriever.getFrameAtTime(
                    1_000_000L,
                    MediaMetadataRetriever.OPTION_CLOSEST_SYNC,
                )?.let { bmp ->
                    val scale = maxPx.toFloat() / maxOf(bmp.width, bmp.height).coerceAtLeast(1)
                    if (scale < 1f) {
                        Bitmap.createScaledBitmap(
                            bmp,
                            (bmp.width * scale).toInt().coerceAtLeast(1),
                            (bmp.height * scale).toInt().coerceAtLeast(1),
                            true,
                        )
                    } else {
                        bmp
                    }
                }
            } ?: return false
            outFile.parentFile?.mkdirs()
            val tmp = File(outFile.parentFile, ".${outFile.name}.tmp")
            FileOutputStream(tmp).use { fos ->
                frame.compress(Bitmap.CompressFormat.PNG, 90, fos)
            }
            frame.recycle()
            tmp.renameTo(outFile) || run {
                tmp.copyTo(outFile, overwrite = true)
                tmp.delete()
                true
            }
        } catch (_: Exception) {
            false
        } finally {
            try {
                retriever.release()
            } catch (_: Exception) {
            }
        }
    }
}
