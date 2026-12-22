import 'dart:convert';
import 'dart:io';
import 'package:nexus_bridge_dart_client/nexus_bridge.dart';

double _percentile(List<double> sorted, double p) {
  final idx = ((sorted.length * p).ceil() - 1).clamp(0, sorted.length - 1);
  return sorted[idx];
}

void main(List<String> args) {
  final dllPath = args.isNotEmpty
      ? args.first
      : (Platform.environment['NEXUS_BRIDGE_DLL'] ??
          r'C:\nexus-bench\target\release\nexus_bridge_spike.dll');
  final dllBytes = File(dllPath).lengthSync();
  final bridge = NexusBridge(dllPath);

  // Warmup
  for (var i = 0; i < 200; i++) {
    bridge.queryBatch('warmup', limit: 20);
  }

  final rssBeforeMb = ProcessInfo.currentRss / (1024 * 1024);

  // 10,000 typed batch round-trips (20 items each)
  const iters = 10000;
  final batchUs = List<double>.filled(iters, 0);
  final sw = Stopwatch();
  for (var i = 0; i < iters; i++) {
    sw
      ..reset()
      ..start();
    final resp = bridge.queryBatch('nexus café 年度报告', limit: 20);
    sw.stop();
    if ((resp['items'] as List).length != 20) {
      throw StateError('unexpected item count');
    }
    batchUs[i] = sw.elapsedMicroseconds.toDouble();
  }
  final rssAfterBatchMb = ProcessInfo.currentRss / (1024 * 1024);
  batchUs.sort();

  // 500 x 64 KB binary buffer transfers
  const binIters = 500;
  final binUs = List<double>.filled(binIters, 0);
  for (var i = 0; i < binIters; i++) {
    sw
      ..reset()
      ..start();
    final buf = bridge.fetchThumbnail(64 * 1024);
    sw.stop();
    if (buf.length != 64 * 1024) {
      throw StateError('unexpected buffer size');
    }
    binUs[i] = sw.elapsedMicroseconds.toDouble();
  }
  final rssAfterBinMb = ProcessInfo.currentRss / (1024 * 1024);
  binUs.sort();

  final report = {
    'dll_path': dllPath,
    'dll_bytes': dllBytes,
    'abi_version': bridge.abiVersion(),
    'batch_iters': iters,
    'batch_p50_us': _percentile(batchUs, 0.50),
    'batch_p95_us': _percentile(batchUs, 0.95),
    'batch_p99_us': _percentile(batchUs, 0.99),
    'batch_mean_us': batchUs.reduce((a, b) => a + b) / iters,
    'bin_64k_iters': binIters,
    'bin_64k_p50_us': _percentile(binUs, 0.50),
    'bin_64k_p95_us': _percentile(binUs, 0.95),
    'bin_64k_p99_us': _percentile(binUs, 0.99),
    'rss_before_mb': rssBeforeMb,
    'rss_after_10k_batch_mb': rssAfterBatchMb,
    'rss_after_500_bin_mb': rssAfterBinMb,
    'rss_delta_mb': rssAfterBinMb - rssBeforeMb,
  };

  final outPath = r'C:\nexus-bench\bridge_results.json';
  File(outPath).writeAsStringSync(const JsonEncoder.withIndent('  ').convert(report));
  print(const JsonEncoder.withIndent('  ').convert(report));
}
