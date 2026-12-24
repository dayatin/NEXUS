package dev.nexus.nexus_app

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import com.google.android.gms.tasks.Tasks
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.label.ImageLabeling
import com.google.mlkit.vision.label.defaults.ImageLabelerOptions
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import io.flutter.embedding.android.FlutterFragmentActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.io.FileOutputStream
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class MainActivity : FlutterFragmentActivity() {
    companion object {
        private const val CHANNEL = "dev.nexus.nexus_app/platform"
        private const val REQ_MEDIA_PERMS = 4091
    }

    private var pendingPermResult: MethodChannel.Result? = null
    private val thumbExecutor = Executors.newFixedThreadPool(2)
    private val mlExecutor = Executors.newSingleThreadExecutor()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val textRecognizer by lazy {
        TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS)
    }
    private val imageLabeler by lazy {
        ImageLabeling.getClient(
            ImageLabelerOptions.Builder()
                .setConfidenceThreshold(0.55f)
                .build(),
        )
    }
    private var mlInitialized = false

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, CHANNEL)
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "getAppDataDir" -> {
                        result.success(applicationContext.filesDir.absolutePath)
                    }
                    "authenticateBiometric" -> {
                        val reason = call.argument<String>("reason") ?: "Unlock private folder"
                        promptBiometric(reason, result)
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
                    "getVideoStoryboard" -> {
                        val sourcePath = call.argument<String>("sourcePath")
                        val cachePath = call.argument<String>("cachePath")
                        val maxPx = (call.argument<Int>("maxPx") ?: 320).coerceIn(64, 640)
                        if (sourcePath.isNullOrBlank() || cachePath.isNullOrBlank()) {
                            result.success(mapOf("available" to false))
                            return@setMethodCallHandler
                        }
                        thumbExecutor.execute {
                            val payload = extractVideoStoryboard(sourcePath, cachePath, maxPx)
                            mainHandler.post { result.success(payload) }
                        }
                    }
                    "analyzeImageOnDevice" -> {
                        val sourcePath = call.argument<String>("sourcePath")
                        val minConfidence =
                            (call.argument<Double>("minConfidence") ?: 0.55).toFloat()
                        if (sourcePath.isNullOrBlank()) {
                            result.success(
                                mapOf(
                                    "available" to true,
                                    "ocrText" to "",
                                    "labels" to emptyList<Map<String, Any>>(),
                                    "error" to "empty path",
                                ),
                            )
                            return@setMethodCallHandler
                        }
                        mlExecutor.execute {
                            val payload = analyzeImageOnDevice(sourcePath, minConfidence)
                            mainHandler.post { result.success(payload) }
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
        mlExecutor.shutdownNow()
        if (mlInitialized) {
            try {
                textRecognizer.close()
            } catch (_: Exception) {
            }
            try {
                imageLabeler.close()
            } catch (_: Exception) {
            }
        }
        super.onDestroy()
    }

    private fun decodeBoundedBitmap(sourcePath: String, maxEdge: Int = 1024): Bitmap? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(sourcePath, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        var sample = 1
        while (bounds.outWidth / sample > maxEdge || bounds.outHeight / sample > maxEdge) {
            sample *= 2
        }
        val opts = BitmapFactory.Options().apply { inSampleSize = sample }
        return BitmapFactory.decodeFile(sourcePath, opts)
    }

    private fun analyzeImageOnDevice(
        sourcePath: String,
        minConfidence: Float,
    ): Map<String, Any> {
        val file = File(sourcePath)
        if (!file.isFile) {
            return mapOf(
                "available" to true,
                "ocrText" to "",
                "labels" to emptyList<Map<String, Any>>(),
                "error" to "file not found",
            )
        }
        var bitmap: Bitmap? = null
        return try {
            bitmap = decodeBoundedBitmap(sourcePath, 1024) ?: return mapOf(
                "available" to true,
                "ocrText" to "",
                "labels" to emptyList<Map<String, Any>>(),
                "error" to "decode failed",
            )
            mlInitialized = true
            val input = InputImage.fromBitmap(bitmap, 0)
            val ocrTask = textRecognizer.process(input)
            val labelTask = imageLabeler.process(input)
            val ocrText = try {
                Tasks.await(ocrTask, 10, TimeUnit.SECONDS).text.trim()
            } catch (_: Exception) {
                ""
            }
            val labels = try {
                Tasks.await(labelTask, 10, TimeUnit.SECONDS)
                    .filter { it.confidence >= minConfidence }
                    .sortedByDescending { it.confidence }
                    .take(12)
                    .map {
                        mapOf(
                            "text" to it.text.trim(),
                            "confidence" to it.confidence.toDouble(),
                        )
                    }
            } catch (_: Exception) {
                emptyList<Map<String, Any>>()
            }
            val colors = extractDominantColors(bitmap)
            mapOf(
                "available" to true,
                "ocrText" to ocrText,
                "labels" to labels,
                "colors" to colors,
            )
        } catch (e: Exception) {
            mapOf(
                "available" to true,
                "ocrText" to "",
                "labels" to emptyList<Map<String, Any>>(),
                "colors" to emptyList<String>(),
                "error" to (e.message ?: "ml kit error"),
            )
        } finally {
            bitmap?.recycle()
        }
    }

    private fun extractDominantColors(bitmap: Bitmap, maxLabels: Int = 3): List<String> {
        val w = bitmap.width
        val h = bitmap.height
        if (w <= 0 || h <= 0) return emptyList()
        val stepX = maxOf(1, w / 48)
        val stepY = maxOf(1, h / 48)
        val counts = HashMap<String, Int>()
        val hsv = FloatArray(3)
        var sampled = 0
        var y = 0
        while (y < h) {
            var x = 0
            while (x < w) {
                val pixel = bitmap.getPixel(x, y)
                android.graphics.Color.colorToHSV(pixel, hsv)
                val hue = hsv[0]
                val sat = hsv[1]
                val value = hsv[2]
                val name = when {
                    value < 0.16f -> "black"
                    sat < 0.15f -> if (value > 0.82f) "white" else "gray"
                    hue < 15f || hue >= 345f ->
                        if (value < 0.45f && sat < 0.65f) "brown" else "red"
                    hue < 42f -> if (value < 0.52f) "brown" else "orange"
                    hue < 72f -> if (value < 0.45f) "brown" else "yellow"
                    hue < 165f -> "green"
                    hue < 255f -> "blue"
                    hue < 295f -> "purple"
                    else -> "pink"
                }
                counts[name] = (counts[name] ?: 0) + 1
                sampled++
                x += stepX
            }
            y += stepY
        }
        if (sampled == 0) return emptyList()
        val minCount = maxOf(1, Math.ceil(sampled * 0.08).toInt())
        return counts.entries
            .filter { it.value >= minCount }
            .sortedWith(compareByDescending<Map.Entry<String, Int>> { it.value }.thenBy { it.key })
            .take(maxLabels)
            .map { it.key }
    }

    private fun extractVideoStoryboard(
        sourcePath: String,
        cachePath: String,
        maxPx: Int,
    ): Map<String, Any> {
        val baseOut = File(cachePath)
        val stem = baseOut.nameWithoutExtension
        val parentDir = baseOut.parentFile ?: return mapOf("available" to false)
        val retriever = MediaMetadataRetriever()
        return try {
            retriever.setDataSource(sourcePath)
            val durationMs = retriever
                .extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)
                ?.toLongOrNull()
                ?.coerceAtLeast(0L) ?: 0L
            val ratios = doubleArrayOf(0.10, 0.35, 0.60, 0.85)
            val timestampsMs = if (durationMs > 0L) {
                ratios.map { (durationMs * it).toLong() }
            } else {
                listOf(1_000L, 2_000L, 3_000L, 4_000L)
            }
            parentDir.mkdirs()
            val framePaths = mutableListOf<String>()
            val savedTimestamps = mutableListOf<Long>()
            for ((idx, tsMs) in timestampsMs.withIndex()) {
                val frameFile = File(parentDir, "${stem}_f$idx.png")
                if (!frameFile.isFile || frameFile.length() <= 16L) {
                    val timeUs = tsMs * 1_000L
                    val bmp = extractScaledFrame(retriever, timeUs, maxPx) ?: continue
                    val tmp = File(parentDir, ".${frameFile.name}.tmp")
                    FileOutputStream(tmp).use { fos ->
                        bmp.compress(Bitmap.CompressFormat.PNG, 85, fos)
                    }
                    bmp.recycle()
                    if (!tmp.renameTo(frameFile)) {
                        tmp.copyTo(frameFile, overwrite = true)
                        tmp.delete()
                    }
                }
                if (frameFile.isFile && frameFile.length() > 16L) {
                    framePaths.add(frameFile.absolutePath)
                    savedTimestamps.add(tsMs)
                }
            }
            mapOf(
                "available" to framePaths.isNotEmpty(),
                "durationMs" to durationMs,
                "framePaths" to framePaths,
                "frameTimestampsMs" to savedTimestamps,
            )
        } catch (_: Exception) {
            mapOf("available" to false)
        } finally {
            try {
                retriever.release()
            } catch (_: Exception) {
            }
        }
    }

    private fun extractScaledFrame(
        retriever: MediaMetadataRetriever,
        timeUs: Long,
        maxPx: Int,
    ): Bitmap? {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            retriever.getScaledFrameAtTime(
                timeUs,
                MediaMetadataRetriever.OPTION_CLOSEST_SYNC,
                maxPx,
                maxPx,
            )
        } else {
            retriever.getFrameAtTime(
                timeUs,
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
        }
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

    private fun promptBiometric(reason: String, result: MethodChannel.Result) {
        val manager = BiometricManager.from(this)
        val authenticators =
            BiometricManager.Authenticators.BIOMETRIC_STRONG or
                BiometricManager.Authenticators.BIOMETRIC_WEAK
        if (manager.canAuthenticate(authenticators) != BiometricManager.BIOMETRIC_SUCCESS) {
            result.success(
                mapOf(
                    "available" to false,
                    "authenticated" to false,
                    "error" to "Biometrics not enrolled on this device; use PIN instead.",
                ),
            )
            return
        }
        val executor = ContextCompat.getMainExecutor(this)
        var replied = false
        val prompt = BiometricPrompt(
            this,
            executor,
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(authResult: BiometricPrompt.AuthenticationResult) {
                    if (!replied) {
                        replied = true
                        result.success(mapOf("available" to true, "authenticated" to true))
                    }
                }

                override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                    if (!replied) {
                        replied = true
                        result.success(
                            mapOf(
                                "available" to true,
                                "authenticated" to false,
                                "error" to errString.toString(),
                            ),
                        )
                    }
                }

                override fun onAuthenticationFailed() {
                    // BiometricPrompt stays open for retry; do not complete MethodChannel yet.
                }
            },
        )
        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle("Unlock Private Folder")
            .setSubtitle(reason)
            .setNegativeButtonText("Use PIN")
            .setAllowedAuthenticators(authenticators)
            .build()
        prompt.authenticate(info)
    }
}
