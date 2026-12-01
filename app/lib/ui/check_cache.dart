import 'dart:convert';

import 'package:shared_preferences/shared_preferences.dart';

import '../src/rust/api/recipes.dart';

/// The last readiness check of a recipe on a machine, per set of choices, kept across
/// app restarts so opening a recipe doesn't run a check job.
class CheckCache {
  static const _key = 'recipes.checks';
  static const _keep = 200;
  static Map<String, dynamic>? _all;

  /// A check older than this is done again before running.
  static const fresh = Duration(minutes: 30);

  static String key(String machineId, String recipe, String? project, Map<String, String> given) {
    final choices = (given.entries.toList()..sort((a, b) => a.key.compareTo(b.key)))
        .map((e) => '${e.key}=${e.value}')
        .join('&');
    return '$machineId|$recipe|${project ?? ''}|$choices';
  }

  static Future<Map<String, dynamic>> _load() async {
    if (_all != null) return _all!;
    try {
      final raw = (await SharedPreferences.getInstance()).getString(_key);
      _all = raw == null ? {} : jsonDecode(raw) as Map<String, dynamic>;
    } catch (_) {
      _all = {};
    }
    return _all!;
  }

  /// The saved result and when it was taken, or null.
  static Future<(DateTime, List<ToolCheck>)?> get(String key) async {
    final entry = (await _load())[key] as Map<String, dynamic>?;
    if (entry == null) return null;
    try {
      final at = DateTime.fromMillisecondsSinceEpoch(entry['at'] as int);
      final tools = [
        for (final t in entry['tools'] as List)
          ToolCheck(
            id: t['id'] as String,
            name: t['name'] as String,
            about: t['about'] as String,
            version: t['version'] as String?,
            present: t['present'] as bool,
            found: t['found'] as String,
            machineWide: t['machineWide'] as bool,
          ),
      ];
      return (at, tools);
    } catch (_) {
      return null;
    }
  }

  static Future<void> put(String key, DateTime at, List<ToolCheck> tools) async {
    final all = await _load();
    all.remove(key);
    all[key] = {
      'at': at.millisecondsSinceEpoch,
      'tools': [
        for (final t in tools)
          {
            'id': t.id,
            'name': t.name,
            'about': t.about,
            'version': t.version,
            'present': t.present,
            'found': t.found,
            'machineWide': t.machineWide,
          },
      ],
    };
    // Oldest first: drop the oldest beyond the limit.
    while (all.length > _keep) {
      all.remove(all.keys.first);
    }
    try {
      await (await SharedPreferences.getInstance()).setString(_key, jsonEncode(all));
    } catch (_) {
      // Only a convenience.
    }
  }
}

/// "just now", "12 min ago", "3 h ago", "2 days ago".
String ago(DateTime at) {
  final d = DateTime.now().difference(at);
  if (d.inMinutes < 1) return 'just now';
  if (d.inMinutes < 60) return '${d.inMinutes} min ago';
  if (d.inHours < 48) return '${d.inHours} h ago';
  return '${d.inDays} days ago';
}
