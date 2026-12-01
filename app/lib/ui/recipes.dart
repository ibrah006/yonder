import 'dart:async';

import 'package:flutter/material.dart';

import '../src/rust/api/recipes.dart';
import '../src/rust/api/yonder.dart';
import 'check_cache.dart';
import 'format.dart';
import 'projects.dart';
import 'theme.dart';
import 'widgets.dart';

/// Recipes on one machine: pick a project and a recipe, choose its options, see what
/// the machine has (and set up what's missing), then run it.
class RecipesTab extends StatefulWidget {
  const RecipesTab({super.key, required this.app, required this.machine, this.onStarted});

  final YonderApp app;
  final Machine machine;

  /// A recipe started: show its job.
  final ValueChanged<Job>? onStarted;

  @override
  State<RecipesTab> createState() => _RecipesTabState();
}

class _RecipesTabState extends State<RecipesTab> {
  final project = TextEditingController();
  final search = TextEditingController();
  List<RecipeSummary> recipes = [];
  String? selected;

  String get _platform => switch (widget.machine.os) {
        'win' => 'windows',
        'mac' => 'macos',
        _ => 'linux',
      };

  @override
  void initState() {
    super.initState();
    Projects.recent().then((list) {
      if (!mounted) return;
      if (list.isNotEmpty && project.text.isEmpty) project.text = list.first;
      _load();
    });
  }

  @override
  void dispose() {
    project.dispose();
    search.dispose();
    super.dispose();
  }

  void _load() {
    final p = project.text.trim();
    setState(() {
      recipes = recipeList(project: p.isEmpty ? null : p);
      // Keep the selection; else the first that fits and runs here.
      if (selected == null || !recipes.any((r) => r.id == selected)) {
        selected = recipes.where((r) => r.fits && r.platforms.contains(_platform)).firstOrNull?.id ??
            recipes.firstOrNull?.id;
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final text = Theme.of(context).textTheme;
    final q = search.text.trim().toLowerCase();
    final shown = recipes
        .where((r) => q.isEmpty || '${r.name} ${r.summary} ${r.category}'.toLowerCase().contains(q))
        .toList();
    final recipe = recipes.where((r) => r.id == selected).firstOrNull;
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SizedBox(
          width: 340,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 16, 16, 8),
                child: ProjectFolderField(controller: project, onChanged: _load),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 4, 16, 8),
                child: TextField(
                  controller: search,
                  onChanged: (_) => setState(() {}),
                  decoration: const InputDecoration(
                    hintText: 'Search recipes',
                    prefixIcon: Icon(Icons.search_rounded, size: 18),
                    isDense: true,
                  ),
                ),
              ),
              Expanded(
                child: shown.isEmpty
                    ? const EmptyState(icon: Icons.menu_book_outlined, title: 'No recipes match')
                    : ListView(
                        padding: const EdgeInsets.fromLTRB(8, 0, 8, 16),
                        children: [
                          for (final (i, r) in shown.indexed) ...[
                            if (i == 0 || shown[i - 1].fits != r.fits || shown[i - 1].category != r.category)
                              Padding(
                                padding: const EdgeInsets.fromLTRB(10, 14, 10, 6),
                                child: Text(
                                  (r.fits ? 'Fits this project' : r.category).toUpperCase(),
                                  style: text.labelSmall?.copyWith(color: scheme.onSurfaceVariant),
                                ),
                              ),
                            _RecipeTile(
                              recipe: r,
                              selected: r.id == selected,
                              runsHere: r.platforms.contains(_platform),
                              onTap: () => setState(() => selected = r.id),
                            ),
                          ],
                        ],
                      ),
              ),
            ],
          ),
        ),
        const VerticalDivider(width: 1),
        Expanded(
          child: recipe == null
              ? const EmptyState(icon: Icons.menu_book_outlined, title: 'Pick a recipe')
              : !recipe.platforms.contains(_platform)
                  ? EmptyState(
                      icon: Icons.block_rounded,
                      title: "${recipe.name} doesn't run on ${widget.machine.name}",
                      message: 'It runs on ${recipe.platforms.join(', ')}.',
                    )
                  : _RecipePanel(
                      key: ValueKey('${recipe.id} ${project.text.trim()}'),
                      app: widget.app,
                      machine: widget.machine,
                      summary: recipe,
                      project: project.text.trim().isEmpty ? null : project.text.trim(),
                      onStarted: widget.onStarted,
                    ),
        ),
      ],
    );
  }
}

class _RecipeTile extends StatelessWidget {
  const _RecipeTile({required this.recipe, required this.selected, required this.runsHere, required this.onTap});

  final RecipeSummary recipe;
  final bool selected;
  final bool runsHere;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final text = Theme.of(context).textTheme;
    return Opacity(
      opacity: runsHere ? 1 : 0.5,
      child: Material(
        color: selected ? scheme.secondaryContainer : Colors.transparent,
        borderRadius: BorderRadius.circular(10),
        child: InkWell(
          borderRadius: BorderRadius.circular(10),
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.all(10),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(children: [
                  if (recipe.fits) ...[Icon(Icons.star_rounded, size: 16, color: scheme.primary), const SizedBox(width: 4)],
                  Expanded(child: Text(recipe.name, style: text.titleSmall)),
                  for (final p in recipe.platforms) _PlatformBadge(p),
                ]),
                const SizedBox(height: 4),
                Text(recipe.summary,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: text.bodySmall?.copyWith(color: scheme.onSurfaceVariant)),
                if (recipe.saved || recipe.source != 'built in') ...[
                  const SizedBox(height: 6),
                  Wrap(spacing: 6, children: [
                    if (recipe.saved) Pill('saved for this project', color: scheme.primary, icon: Icons.bookmark_rounded),
                    if (recipe.source != 'built in') Pill(recipe.source, color: scheme.tertiary),
                  ]),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _PlatformBadge extends StatelessWidget {
  const _PlatformBadge(this.platform);
  final String platform;

  @override
  Widget build(BuildContext context) {
    final icon = switch (platform) {
      'windows' => Icons.window_rounded,
      'macos' => Icons.apple_rounded,
      _ => Icons.terminal_rounded,
    };
    return Padding(
      padding: const EdgeInsets.only(left: 4),
      child: Tooltip(message: platform, child: Icon(icon, size: 15, color: Theme.of(context).colorScheme.outline)),
    );
  }
}

/// One recipe: options, readiness, run.
class _RecipePanel extends StatefulWidget {
  const _RecipePanel({
    super.key,
    required this.app,
    required this.machine,
    required this.summary,
    required this.project,
    this.onStarted,
  });

  final YonderApp app;
  final Machine machine;
  final RecipeSummary summary;
  final String? project;
  final ValueChanged<Job>? onStarted;

  @override
  State<_RecipePanel> createState() => _RecipePanelState();
}

class _RecipePanelState extends State<_RecipePanel> {
  /// What the person changed (or the project saved); everything else is a default.
  late Map<String, String> given = recipeSaved(recipe: widget.summary.id, project: widget.project);
  RecipeForm? form;
  String? formError;
  bool advanced = false;

  List<ToolCheck>? tools;

  /// When [tools] was checked (it may come from an earlier visit).
  DateTime? checkedAt;
  bool checking = false;
  bool settingUp = false;
  String? checkError;

  bool starting = false;
  late bool save = !widget.summary.saved && widget.project != null;
  String? runError;

  @override
  void initState() {
    super.initState();
    _form();
    _restore();
  }

  String get _cacheKey => CheckCache.key(widget.machine.id, widget.summary.id, widget.project, given);

  /// The last check for these choices, if there was one; no job runs.
  Future<void> _restore() async {
    final key = _cacheKey;
    final saved = await CheckCache.get(key);
    if (!mounted || key != _cacheKey) return;
    setState(() {
      tools = saved?.$2;
      checkedAt = saved?.$1;
    });
  }

  void _form() {
    try {
      form = recipeForm(recipe: widget.summary.id, os: widget.machine.os, project: widget.project, given: given);
      formError = null;
    } catch (e) {
      form = null;
      formError = errorText(e);
    }
  }

  void _set(String id, String value) {
    setState(() {
      given = {...given, id: value};
      _form();
      // The needed tools may have changed: show what was found for these choices.
      tools = null;
      checkedAt = null;
    });
    _restore();
  }

  Future<void> _check() async {
    setState(() {
      checking = true;
      checkError = null;
    });
    try {
      final key = _cacheKey;
      final result = await widget.app.recipeCheck(
          machineId: widget.machine.id, recipe: widget.summary.id, project: widget.project, given: given);
      final at = DateTime.now();
      await CheckCache.put(key, at, result);
      if (mounted && key == _cacheKey) {
        setState(() {
          tools = result;
          checkedAt = at;
        });
      }
    } catch (e) {
      if (mounted) setState(() => checkError = errorText(e));
    } finally {
      if (mounted) setState(() => checking = false);
    }
  }

  Future<void> _setup() async {
    final missing = tools!.where((t) => !t.present).toList();
    final admin = missing.where((t) => t.machineWide).map((t) => t.name).toList();
    final ok = await confirm(
      context,
      title: 'Set up ${widget.machine.name}?',
      message: 'Installs ${missing.map((t) => t.name).join(', ')}.'
          '${admin.isEmpty ? '' : '\n\n${admin.join(', ')} install${admin.length == 1 ? 's' : ''} for every account, '
              'as administrator (needs the Admin permission on the machine).'}'
          '\n\nThis can take a while; the first Visual Studio install takes 20+ minutes.',
      action: 'Set up',
    );
    if (!ok || !mounted) return;
    setState(() {
      settingUp = true;
      checkError = null;
    });
    try {
      await widget.app.recipeSetup(
        machineId: widget.machine.id,
        recipe: widget.summary.id,
        project: widget.project,
        given: given,
        missing: missing.map((t) => t.id).toList(),
      );
      if (mounted) toast(context, '${widget.machine.name} is set up', icon: Icons.check_rounded);
    } catch (e) {
      if (mounted) setState(() => checkError = errorText(e));
    } finally {
      if (mounted) setState(() => settingUp = false);
    }
    await _check();
  }

  Future<void> _run() async {
    // Check first only when there's no recent check for these choices.
    final at = checkedAt;
    if (tools == null || at == null || DateTime.now().difference(at) > CheckCache.fresh) {
      await _check();
      if (!mounted || tools == null) return;
    }
    if (tools!.any((t) => !t.present)) {
      setState(() => runError = "${widget.machine.name} is missing tools for these choices: set them up first.");
      return;
    }
    setState(() {
      starting = true;
      runError = null;
    });
    try {
      final job = await widget.app.recipeRun(
        machineId: widget.machine.id,
        recipe: widget.summary.id,
        project: widget.project,
        given: given,
        save: save,
      );
      if (widget.project != null) await Projects.remember(widget.project!, widget.machine.id, job.cwd ?? '');
      if (!mounted) return;
      toast(context, '${widget.summary.name} started; results come back when it succeeds', icon: Icons.play_arrow_rounded);
      widget.onStarted?.call(job);
    } catch (e) {
      if (mounted) setState(() => runError = errorText(e));
    } finally {
      if (mounted) setState(() => starting = false);
    }
  }

  /// Why Run can't be pressed yet, or null.
  String? _whyNot(List<String> problems, bool ready) {
    if (widget.project == null && widget.summary.usesProject) return 'Choose the project folder first.';
    if (problems.isNotEmpty) return 'Fix the options above first.';
    if (checking || settingUp) return 'Checking ${widget.machine.name}…';
    // Not checked yet (or long ago): Run checks first.
    if (tools != null && !ready) return 'Set up the missing tools first.';
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final text = Theme.of(context).textTheme;
    final form = this.form;
    if (form == null) {
      return EmptyState(icon: Icons.error_outline, title: "This recipe can't be used", message: formError);
    }
    final visible = form.options.where((o) => !o.hidden).toList();
    final basic = visible.where((o) => !o.advanced).toList();
    final extra = visible.where((o) => o.advanced).toList();
    final problems = [
      ...form.problems,
      for (final o in form.options)
        if (o.problem != null) o.problem!,
    ];
    final missing = tools?.where((t) => !t.present).toList() ?? [];
    final ready = tools != null && missing.isEmpty;
    return ListView(
      padding: const EdgeInsets.fromLTRB(28, 24, 28, 40),
      children: [
        Text(form.name, style: text.headlineSmall),
        const SizedBox(height: 4),
        Text(form.summary, style: text.bodyMedium?.copyWith(color: scheme.onSurfaceVariant)),
        if (widget.project == null && widget.summary.usesProject) ...[
          const SizedBox(height: 12),
          Notice(
            icon: Icons.folder_off_outlined,
            color: scheme.tertiary,
            text: 'Choose the project folder on the left: the recipe takes its defaults from it, '
                'and Yonder sends it to the machine.',
          ),
        ],
        const SizedBox(height: 20),
        Section(title: 'Options', children: [
          for (final o in basic) _OptionInput(field: o, onChanged: (v) => _set(o.id, v)),
          if (extra.isNotEmpty) ...[
            TextButton.icon(
              onPressed: () => setState(() => advanced = !advanced),
              icon: Icon(advanced ? Icons.expand_less_rounded : Icons.expand_more_rounded, size: 18),
              label: Text(advanced ? 'Fewer options' : 'More options (${extra.length})'),
            ),
            if (advanced)
              for (final o in extra) _OptionInput(field: o, onChanged: (v) => _set(o.id, v)),
          ],
        ]),
        const SizedBox(height: 16),
        Section(
          title: 'On ${widget.machine.name}',
          subtitle: checking
              ? 'Checking the tools these choices need…'
              : checkedAt == null
                  ? 'The tools these choices need · not checked yet'
                  : 'The tools these choices need · checked ${ago(checkedAt!)}',
          trailing: tools == null
              ? null
              : TextButton.icon(
                  onPressed: checking || settingUp ? null : _check,
                  icon: checking
                      ? const SizedBox(width: 14, height: 14, child: CircularProgressIndicator(strokeWidth: 2))
                      : const Icon(Icons.refresh_rounded, size: 18),
                  label: const Text('Check again'),
                ),
          children: [
            if (checking && tools == null)
              const Padding(
                padding: EdgeInsets.all(12),
                child: Row(children: [
                  SizedBox(width: 16, height: 16, child: CircularProgressIndicator(strokeWidth: 2)),
                  SizedBox(width: 10),
                  Text('Checking…'),
                ]),
              )
            else if (tools == null)
              Align(
                alignment: Alignment.centerLeft,
                child: Wrap(spacing: 12, crossAxisAlignment: WrapCrossAlignment.center, children: [
                  OutlinedButton.icon(
                    onPressed: checking ? null : _check,
                    icon: const Icon(Icons.fact_check_outlined, size: 18),
                    label: Text('Check ${widget.machine.name}'),
                  ),
                  Text('Or just run: it checks first.',
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(color: Theme.of(context).colorScheme.outline)),
                ]),
              )
            else ...[
              for (final t in tools!) _ToolRow(tool: t),
              if (missing.isNotEmpty) ...[
                const SizedBox(height: 8),
                Align(
                  alignment: Alignment.centerLeft,
                  child: FilledButton.tonalIcon(
                    onPressed: settingUp ? null : _setup,
                    icon: settingUp
                        ? const SizedBox(width: 16, height: 16, child: CircularProgressIndicator(strokeWidth: 2))
                        : const Icon(Icons.download_rounded, size: 18),
                    label: Text(settingUp ? 'Setting up…' : 'Set up ${missing.length} missing'),
                  ),
                ),
              ],
            ],
            if (checkError != null) ErrorText(checkError!),
          ],
        ),
        const SizedBox(height: 16),
        Section(title: 'What happens', children: [
          Text(
            [
              if (widget.project != null) 'Sends ${folderName(widget.project!)}',
              ...form.steps,
              if (form.bringBack.isNotEmpty) 'brings back ${form.bringBack.join(', ')}',
            ].join('  →  '),
            style: text.bodyMedium,
          ),
          if (form.secrets.isNotEmpty) ...[
            const SizedBox(height: 8),
            Text('Uses the saved secret${form.secrets.length == 1 ? '' : 's'} ${form.secrets.join(', ')}.',
                style: text.bodySmall?.copyWith(color: scheme.onSurfaceVariant)),
          ],
        ]),
        const SizedBox(height: 20),
        if (problems.isNotEmpty) ...[for (final p in problems) ErrorText(p), const SizedBox(height: 8)],
        Row(children: [
          FilledButton.icon(
            onPressed: starting || _whyNot(problems, ready) != null ? null : _run,
            icon: starting
                ? const SizedBox(width: 16, height: 16, child: CircularProgressIndicator(strokeWidth: 2))
                : const Icon(Icons.play_arrow_rounded, size: 18),
            label: Text(starting ? 'Sending…' : 'Run ${form.name}'),
          ),
          const SizedBox(width: 12),
          if (widget.project != null)
            Flexible(
              child: CheckboxListTile(
                value: save,
                onChanged: (v) => setState(() => save = v ?? false),
                dense: true,
                controlAffinity: ListTileControlAffinity.leading,
                contentPadding: EdgeInsets.zero,
                title: const Text('Save these choices in the project (.yonder/use.toml)'),
              ),
            ),
        ]),
        if (_whyNot(problems, ready) case final why?)
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: Text(why, style: text.bodySmall?.copyWith(color: scheme.outline)),
          ),
        if (runError != null) ErrorText(runError!),
      ],
    );
  }
}

class _ToolRow extends StatelessWidget {
  const _ToolRow({required this.tool});
  final ToolCheck tool;

  @override
  Widget build(BuildContext context) {
    final tones = Tones.of(context);
    final text = Theme.of(context).textTheme;
    final scheme = Theme.of(context).colorScheme;
    final name = tool.version == null ? tool.name : '${tool.name} ${tool.version}';
    return Tooltip(
      message: tool.about,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 5),
        child: Row(children: [
          Icon(tool.present ? Icons.check_circle_rounded : Icons.cancel_rounded,
              size: 18, color: tool.present ? tones.ok : tones.warn),
          const SizedBox(width: 10),
          SizedBox(width: 240, child: Text(name, style: text.bodyMedium)),
          Expanded(
            child: Text(
              tool.present
                  ? tool.found
                  : '${tool.found.isEmpty ? 'missing' : tool.found}'
                      '${tool.machineWide ? ' · installs for every account (admin)' : ' · installs for the build account'}',
              overflow: TextOverflow.ellipsis,
              style: text.bodySmall?.copyWith(color: scheme.onSurfaceVariant),
            ),
          ),
        ]),
      ),
    );
  }
}

/// One option, drawn for its kind.
class _OptionInput extends StatefulWidget {
  const _OptionInput({required this.field, required this.onChanged});
  final OptionField field;
  final ValueChanged<String> onChanged;

  @override
  State<_OptionInput> createState() => _OptionInputState();
}

class _OptionInputState extends State<_OptionInput> {
  late final controller = TextEditingController(text: widget.field.value);
  Timer? debounce;

  @override
  void dispose() {
    debounce?.cancel();
    controller.dispose();
    super.dispose();
  }

  void _typed(String v) {
    debounce?.cancel();
    debounce = Timer(const Duration(milliseconds: 350), () => widget.onChanged(v));
  }

  @override
  Widget build(BuildContext context) {
    final f = widget.field;
    final text = Theme.of(context).textTheme;
    final scheme = Theme.of(context).colorScheme;
    final help = f.help == null
        ? null
        : Text(f.help!, style: text.bodySmall?.copyWith(color: scheme.onSurfaceVariant));
    final Widget input = switch (f.kind) {
      'bool' => SwitchListTile(
          value: f.value == 'true',
          onChanged: (v) => widget.onChanged('$v'),
          title: Text(f.label),
          subtitle: help,
          contentPadding: EdgeInsets.zero,
          dense: true,
        ),
      'choice' when f.choiceValues.length <= 3 && f.choiceLabels.every((l) => l.length < 28) => Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(f.label, style: text.labelLarge),
            const SizedBox(height: 6),
            SegmentedButton<String>(
              segments: [
                for (final (i, v) in f.choiceValues.indexed)
                  ButtonSegment(value: v, label: Text(f.choiceLabels[i])),
              ],
              selected: {f.value},
              showSelectedIcon: false,
              onSelectionChanged: (s) => widget.onChanged(s.first),
            ),
            if (help != null) Padding(padding: const EdgeInsets.only(top: 4), child: help),
          ],
        ),
      'choice' => DropdownButtonFormField<String>(
          initialValue: f.choiceValues.contains(f.value) ? f.value : null,
          isExpanded: true,
          decoration: InputDecoration(labelText: f.label, helperText: f.help, helperMaxLines: 3),
          items: [
            for (final (i, v) in f.choiceValues.indexed)
              DropdownMenuItem(value: v, child: Text(f.choiceLabels[i], overflow: TextOverflow.ellipsis)),
          ],
          onChanged: (v) => v == null ? null : widget.onChanged(v),
        ),
      'list' => TextField(
          controller: controller,
          minLines: 2,
          maxLines: 6,
          style: monoStyle(size: 12.5),
          onChanged: _typed,
          decoration: InputDecoration(
            labelText: f.label,
            helperText: f.help ?? 'One per line',
            errorText: f.problem,
            alignLabelWithHint: true,
          ),
        ),
      _ => TextField(
          controller: controller,
          onChanged: _typed,
          keyboardType: f.kind == 'number' ? TextInputType.number : null,
          decoration: InputDecoration(
            labelText: '${f.label}${f.required_ ? ' *' : ''}',
            helperText: f.help,
            helperMaxLines: 3,
            errorText: f.problem,
          ),
        ),
    };
    return Padding(padding: const EdgeInsets.symmetric(vertical: 6), child: input);
  }
}
