import 'dart:convert';

import 'package:file_selector/file_selector.dart';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../src/rust/api/yonder.dart';
import 'theme.dart';

/// Project folders on this Mac that jobs ran in: the recent ones, and which copy on a
/// machine came from which folder here (so "Run again" sends the latest files first).
class Projects {
  static const _recentKey = 'projects.recent';
  static const _copiesKey = 'projects.copies';
  static const _keep = 8;

  /// Most recent first.
  static Future<List<String>> recent() async {
    try {
      return (await SharedPreferences.getInstance()).getStringList(_recentKey) ?? [];
    } catch (_) {
      return [];
    }
  }

  /// The folder here whose copy is `remoteCwd` on `machineId`, if a job ran from one.
  static Future<String?> localFor(String machineId, String? remoteCwd) async {
    if (remoteCwd == null) return null;
    try {
      final raw = (await SharedPreferences.getInstance()).getString(_copiesKey);
      final copies = raw == null ? const {} : jsonDecode(raw) as Map<String, dynamic>;
      return copies['$machineId\n$remoteCwd'] as String?;
    } catch (_) {
      return null;
    }
  }

  /// Notes that `local` was sent to `machineId` as `remoteCwd`.
  static Future<void> remember(String local, String machineId, String remoteCwd) async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final recent = [local, ...(prefs.getStringList(_recentKey) ?? []).where((p) => p != local)];
      await prefs.setStringList(_recentKey, recent.take(_keep).toList());
      final raw = prefs.getString(_copiesKey);
      final copies = raw == null ? <String, dynamic>{} : jsonDecode(raw) as Map<String, dynamic>;
      copies['$machineId\n$remoteCwd'] = local;
      await prefs.setString(_copiesKey, jsonEncode(copies));
    } catch (_) {
      // Only a convenience: running works without it.
    }
  }

  /// Sends the project at `local` to the machine and runs `command` in its copy there.
  static Future<Job> run(
    YonderApp app,
    Machine machine, {
    required String local,
    required String command,
    String? label,
  }) async {
    final synced = await app.syncProject(machineId: machine.id, folder: local);
    final job = await app.runJob(machineId: machine.id, command: command, cwd: synced.remoteCwd, label: label);
    await remember(local, machine.id, synced.remoteCwd);
    return job;
  }
}

/// The last part of a path, for chips and titles.
String folderName(String path) {
  final parts = path.split('/').where((p) => p.isNotEmpty);
  return parts.isEmpty ? path : parts.last;
}

/// A folder on this Mac: typed, or chosen in the Finder with "Choose…", or picked from
/// recent ones.
class ProjectFolderField extends StatefulWidget {
  const ProjectFolderField({super.key, required this.controller, this.onChanged});

  final TextEditingController controller;
  final VoidCallback? onChanged;

  @override
  State<ProjectFolderField> createState() => _ProjectFolderFieldState();
}

class _ProjectFolderFieldState extends State<ProjectFolderField> {
  List<String> recent = [];

  @override
  void initState() {
    super.initState();
    Projects.recent().then((list) {
      if (!mounted) return;
      setState(() => recent = list);
      // Start from the last project, unless one was given.
      if (widget.controller.text.isEmpty && list.isNotEmpty) _set(list.first);
    });
  }

  void _set(String path) {
    widget.controller.text = path;
    widget.onChanged?.call();
    setState(() {});
  }

  Future<void> _choose() async {
    final current = widget.controller.text.trim();
    final path = await getDirectoryPath(
      confirmButtonText: 'Choose',
      initialDirectory: current.isEmpty ? null : current,
    );
    if (path != null) _set(path);
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final text = Theme.of(context).textTheme;
    final chosen = widget.controller.text.trim();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        LayoutBuilder(builder: (context, box) {
          final field = TextField(
            controller: widget.controller,
            onChanged: (_) {
              widget.onChanged?.call();
              setState(() {});
            },
            style: monoStyle(size: 12.5),
            decoration: const InputDecoration(
              labelText: 'Project folder on this Mac',
              hintText: '~/code/my-app',
              prefixIcon: Icon(Icons.folder_outlined, size: 18),
            ),
          );
          final choose = OutlinedButton.icon(
            onPressed: _choose,
            icon: const Icon(Icons.folder_open_rounded, size: 18),
            label: const Text('Choose…'),
          );
          // A narrow column (the Recipes tab): the button goes under the field.
          if (box.maxWidth < 420) {
            return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
              field,
              const SizedBox(height: 8),
              Align(alignment: Alignment.centerLeft, child: choose),
            ]);
          }
          return Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Expanded(child: field),
            const SizedBox(width: 8),
            Padding(padding: const EdgeInsets.only(top: 4), child: choose),
          ]);
        }),
        if (recent.where((p) => p != chosen).isNotEmpty) ...[
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: [
              for (final p in recent.where((p) => p != chosen).take(5))
                Tooltip(
                  message: p,
                  child: ActionChip(
                    avatar: const Icon(Icons.history_rounded, size: 16),
                    label: Text(folderName(p)),
                    onPressed: () => _set(p),
                  ),
                ),
            ],
          ),
        ],
        const SizedBox(height: 8),
        Text(
          "Yonder sends the project's files (what git sees, plus .yonderinclude; only what "
          'changed) and runs the command in the same folder there.',
          style: text.bodySmall?.copyWith(color: scheme.onSurfaceVariant),
        ),
      ],
    );
  }
}
