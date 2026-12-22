import 'dart:convert';
import 'dart:ffi';
import 'dart:typed_data';
import 'package:ffi/ffi.dart';

const int statusOk = 0;
const int statusInvalidArg = 1;
const int statusCancelled = 2;
const int statusPanic = 3;

final class NexusBytes extends Struct {
  external Pointer<Uint8> ptr;

  @Size()
  external int len;

  @Size()
  external int cap;
}

typedef _AbiVersionNative = Uint32 Function();
typedef _AbiVersionDart = int Function();

typedef _BytesFreeNative = Void Function(NexusBytes buf);
typedef _BytesFreeDart = void Function(NexusBytes buf);

typedef _QueryBatchNative = Int32 Function(
  Pointer<Uint8> reqPtr,
  Size reqLen,
  Pointer<NexusBytes> outBuf,
  Pointer<NexusBytes> errBuf,
);
typedef _QueryBatchDart = int Function(
  Pointer<Uint8> reqPtr,
  int reqLen,
  Pointer<NexusBytes> outBuf,
  Pointer<NexusBytes> errBuf,
);

typedef _FakeThumbNative = Int32 Function(
  Size size,
  Pointer<NexusBytes> outBuf,
  Pointer<NexusBytes> errBuf,
);
typedef _FakeThumbDart = int Function(
  int size,
  Pointer<NexusBytes> outBuf,
  Pointer<NexusBytes> errBuf,
);

typedef _Fnv1aNative = Uint64 Function(Pointer<Uint8> ptr, Size len);
typedef _Fnv1aDart = int Function(Pointer<Uint8> ptr, int len);

typedef _TokenNewNative = Pointer<Void> Function();
typedef _TokenNewDart = Pointer<Void> Function();

typedef _TokenOpNative = Void Function(Pointer<Void> tok);
typedef _TokenOpDart = void Function(Pointer<Void> tok);

typedef _CancelWorkNative = Int32 Function(
  Pointer<Void> tok,
  Uint64 steps,
  Pointer<Uint64> outDone,
);
typedef _CancelWorkDart = int Function(
  Pointer<Void> tok,
  int steps,
  Pointer<Uint64> outDone,
);

typedef _StreamCbNative = Int32 Function(Uint32 idx, Uint32 total);
typedef _StreamChunksNative = Int32 Function(
  Uint32 count,
  Pointer<NativeFunction<_StreamCbNative>> cb,
);
typedef _StreamChunksDart = int Function(
  int count,
  Pointer<NativeFunction<_StreamCbNative>> cb,
);

class BridgeException implements Exception {
  final int code;
  final String message;
  BridgeException(this.code, this.message);

  @override
  String toString() => 'BridgeException(code=$code, message=$message)';
}

class NexusBridge {
  final DynamicLibrary _lib;
  late final _AbiVersionDart _abiVersion;
  late final _BytesFreeDart _bytesFree;
  late final _QueryBatchDart _queryBatch;
  late final _FakeThumbDart _fakeThumb;
  late final _Fnv1aDart _fnv1a;
  late final _TokenNewDart _tokenNew;
  late final _TokenOpDart _tokenCancel;
  late final _TokenOpDart _tokenFree;
  late final _CancelWorkDart _cancelWork;
  late final _StreamChunksDart _streamChunks;

  NexusBridge(String dllPath) : _lib = DynamicLibrary.open(dllPath) {
    _abiVersion = _lib.lookupFunction<_AbiVersionNative, _AbiVersionDart>(
        'nexus_bridge_abi_version');
    _bytesFree = _lib
        .lookupFunction<_BytesFreeNative, _BytesFreeDart>('nexus_bytes_free');
    _queryBatch = _lib
        .lookupFunction<_QueryBatchNative, _QueryBatchDart>('nexus_query_batch');
    _fakeThumb = _lib.lookupFunction<_FakeThumbNative, _FakeThumbDart>(
        'nexus_fake_thumbnail');
    _fnv1a = _lib.lookupFunction<_Fnv1aNative, _Fnv1aDart>('nexus_fnv1a');
    _tokenNew =
        _lib.lookupFunction<_TokenNewNative, _TokenNewDart>('nexus_token_new');
    _tokenCancel = _lib.lookupFunction<_TokenOpNative, _TokenOpDart>(
        'nexus_token_cancel');
    _tokenFree =
        _lib.lookupFunction<_TokenOpNative, _TokenOpDart>('nexus_token_free');
    _cancelWork = _lib.lookupFunction<_CancelWorkNative, _CancelWorkDart>(
        'nexus_cancellable_work');
    _streamChunks =
        _lib.lookupFunction<_StreamChunksNative, _StreamChunksDart>(
            'nexus_stream_chunks');
  }

  int abiVersion() => _abiVersion();

  Uint8List _copyAndFree(NexusBytes buf) {
    try {
      if (buf.ptr == nullptr || buf.len == 0) return Uint8List(0);
      return Uint8List.fromList(buf.ptr.asTypedList(buf.len));
    } finally {
      _bytesFree(buf);
    }
  }

  Map<String, dynamic> queryBatch(
    String query, {
    int limit = 20,
    bool shouldPanic = false,
  }) {
    final reqBytes = utf8.encode(jsonEncode({
      'query': query,
      'limit': limit,
      'should_panic': shouldPanic,
    }));
    final reqPtr = malloc<Uint8>(reqBytes.length);
    final outBuf = calloc<NexusBytes>();
    final errBuf = calloc<NexusBytes>();
    try {
      reqPtr.asTypedList(reqBytes.length).setAll(0, reqBytes);
      final code = _queryBatch(reqPtr, reqBytes.length, outBuf, errBuf);
      if (code != statusOk) {
        final errBytes = _copyAndFree(errBuf.ref);
        _bytesFree(outBuf.ref);
        throw BridgeException(code, utf8.decode(errBytes));
      }
      _bytesFree(errBuf.ref);
      final payload = _copyAndFree(outBuf.ref);
      return jsonDecode(utf8.decode(payload)) as Map<String, dynamic>;
    } finally {
      malloc.free(reqPtr);
      calloc.free(outBuf);
      calloc.free(errBuf);
    }
  }

  Uint8List fetchThumbnail(int sizeBytes) {
    final outBuf = calloc<NexusBytes>();
    final errBuf = calloc<NexusBytes>();
    try {
      final code = _fakeThumb(sizeBytes, outBuf, errBuf);
      if (code != statusOk) {
        final errBytes = _copyAndFree(errBuf.ref);
        _bytesFree(outBuf.ref);
        throw BridgeException(code, utf8.decode(errBytes));
      }
      _bytesFree(errBuf.ref);
      return _copyAndFree(outBuf.ref);
    } finally {
      calloc.free(outBuf);
      calloc.free(errBuf);
    }
  }

  int fnv1aRust(Uint8List data) {
    final ptr = malloc<Uint8>(data.length);
    try {
      ptr.asTypedList(data.length).setAll(0, data);
      return _fnv1a(ptr, data.length);
    } finally {
      malloc.free(ptr);
    }
  }

  static int fnv1aDart(Uint8List data) {
    var hash = BigInt.parse('cbf29ce484222325', radix: 16);
    final prime = BigInt.parse('100000001b3', radix: 16);
    final mask = (BigInt.one << 64) - BigInt.one;
    for (final b in data) {
      hash = ((hash ^ BigInt.from(b)) * prime) & mask;
    }
    return hash.toSigned(64).toInt();
  }

  (int code, int completed) runCancellable(int steps, {bool cancelFirst = false}) {
    final tok = _tokenNew();
    final outDone = malloc<Uint64>();
    try {
      if (cancelFirst) _tokenCancel(tok);
      final code = _cancelWork(tok, steps, outDone);
      return (code, outDone.value);
    } finally {
      _tokenFree(tok);
      malloc.free(outDone);
    }
  }

  (int code, List<int> seen) streamChunks(int count, {int? stopAt}) {
    final seen = <int>[];
    final cb = NativeCallable<_StreamCbNative>.isolateLocal(
      (int idx, int total) {
        seen.add(idx);
        if (stopAt != null && idx >= stopAt) return 1;
        return 0;
      },
      exceptionalReturn: 1,
    );
    try {
      final code = _streamChunks(count, cb.nativeFunction);
      return (code, seen);
    } finally {
      cb.close();
    }
  }
}
