use observatory_domain::{Confidence, MetricResult};

use super::{
    ResultContext, balance_score, density_result, full_coverage, informational_count,
    informational_number, informational_percent, informational_text, lower_is_better,
    percent_result, ratio, scored_count,
};

pub(super) fn result(context: &ResultContext<'_>) -> Option<MetricResult> {
    let definition = context.definition;
    let source = context.source();
    match definition.id {
        "complexity.maximum_nesting" => Some(scored_count(
            definition,
            source.maximum_block_depth,
            lower_is_better(source.maximum_block_depth as f64, 4.0, 12.0),
            Confidence::Medium,
            "Bounded lexical nesting scan",
            source,
        )),
        "errors.swallowed_exceptions" => Some(scored_count(
            definition,
            source.unwrap_expect_count,
            lower_is_better(source.unwrap_expect_count as f64, 0.0, 20.0),
            Confidence::Medium,
            "Lexical error-handling scan",
            source,
        )),
        "errors.panic_abort_density" => Some(density_result(
            definition,
            source.panic_abort_count,
            context.source_lines,
            1.0,
            10.0,
            "Lexical panic and abort scan",
            source,
        )),
        "security.secret_leakage" => Some(scored_count(
            definition,
            source.potential_secret_literals,
            lower_is_better(source.potential_secret_literals as f64, 0.0, 5.0),
            Confidence::Low,
            "Conservative secret-literal heuristic",
            source,
        )),
        "i18n.hardcoded_string_ratio" => {
            let percent = ratio(source.hardcoded_string_lines, context.source_lines);
            Some(percent_result(
                definition,
                percent,
                lower_is_better(percent, 5.0, 50.0),
                Confidence::Low,
                "Language-neutral string-literal heuristic",
                source,
            ))
        }
        "hygiene.doc_density" if context.public_symbol_count > 0 => {
            let percent = ratio(source.documentation_lines, context.public_symbol_count);
            Some(percent_result(
                definition,
                percent,
                percent.min(100.0),
                Confidence::Medium,
                "Documentation-line and public-symbol aggregation",
                source,
            ))
        }
        "architecture.afferent_coupling" => Some(full_coverage(informational_count(
            definition,
            context.facts.graph.afferent_count,
            Confidence::High,
            "Reference graph",
            source,
        ))),
        "architecture.efferent_coupling" => Some(full_coverage(informational_count(
            definition,
            context.facts.graph.efferent_count,
            Confidence::High,
            "Reference graph",
            source,
        ))),
        "architecture.instability" => Some(full_coverage(informational_percent(
            definition,
            context.facts.graph.instability_percent,
            Confidence::High,
            "Reference graph",
            source,
        ))),
        "architecture.cyclic_dependencies" => Some(full_coverage(scored_count(
            definition,
            context.facts.graph.cyclic_file_count,
            lower_is_better(context.facts.graph.cyclic_file_count as f64, 0.0, 10.0),
            Confidence::High,
            "Reference graph cycle analysis",
            source,
        ))),
        "architecture.abstractness" => Some(full_coverage(percent_result(
            definition,
            context.facts.graph.abstractness_percent,
            balance_score(context.facts.graph.abstractness_percent, 35.0),
            Confidence::High,
            "Type and trait symbol index",
            source,
        ))),
        "architecture.distance_main_sequence" => Some(full_coverage(percent_result(
            definition,
            context.facts.graph.distance_main_sequence_percent,
            100.0 - context.facts.graph.distance_main_sequence_percent,
            Confidence::High,
            "Reference graph and type abstraction index",
            source,
        ))),
        "risk.blast_radius" => Some(full_coverage(informational_number(
            definition,
            context.facts.graph.blast_radius_score,
            Confidence::Medium,
            "Efferent coupling and maximum-complexity proxy",
            source,
        ))),
        "risk.attack_surface" => Some(full_coverage(informational_number(
            definition,
            context.facts.graph.attack_surface_score,
            Confidence::Medium,
            "Public API and incoming-reference proxy",
            source,
        ))),
        "concurrency.async_density" if context.function_count > 0 => Some(informational_text(
            definition,
            format!(
                "{:.1}% async functions · {} synchronization primitive marker(s)",
                ratio(source.async_function_count, context.function_count),
                source.synchronization_primitive_count,
            ),
            Confidence::Medium,
            "Lexical async and synchronization scan",
            source,
        )),
        "concurrency.blocking_async_calls" => Some(scored_count(
            definition,
            source.blocking_async_call_count,
            lower_is_better(source.blocking_async_call_count as f64, 0.0, 10.0),
            Confidence::Low,
            "Blocking-call heuristic in async-bearing files",
            source,
        )),
        "memory.unsafe_density" => Some(density_result(
            definition,
            source.unsafe_count,
            context.source_lines,
            2.0,
            30.0,
            "Lexical unsafe-boundary scan",
            source,
        )),
        "memory.allocation_hotspots" => Some(scored_count(
            definition,
            source.allocation_in_loop_count,
            lower_is_better(source.allocation_in_loop_count as f64, 0.0, 20.0),
            Confidence::Low,
            "Allocation-in-loop heuristic",
            source,
        )),
        "performance.algorithmic_complexity" => Some(informational_text(
            definition,
            format!(
                "maximum loop nesting {} · {} nested-iteration hotspot(s)",
                source.maximum_loop_depth, source.nested_iteration_hotspots,
            ),
            Confidence::Low,
            "Nested-iteration heuristic",
            source,
        )),
        "performance.n_plus_one" => Some(scored_count(
            definition,
            source.n_plus_one_candidates,
            lower_is_better(source.n_plus_one_candidates as f64, 0.0, 10.0),
            Confidence::Low,
            "Database and network call-in-loop heuristic",
            source,
        )),
        "performance.io_hygiene" => Some(scored_count(
            definition,
            source.io_in_loop_count,
            lower_is_better(source.io_in_loop_count as f64, 0.0, 10.0),
            Confidence::Low,
            "I/O-in-loop heuristic",
            source,
        )),
        "observability.log_tracing_quality" => {
            let total = source.structured_log_count + source.unstructured_log_count;
            (total > 0).then(|| {
                let percent = ratio(source.structured_log_count, total);
                percent_result(
                    definition,
                    percent,
                    percent,
                    Confidence::Low,
                    "Structured versus unstructured logging heuristic",
                    source,
                )
            })
        }
        "supply_chain.hermetic_build" => Some(full_coverage(informational_text(
            definition,
            if context.facts.repository.has_lockfile {
                "A recognized dependency lockfile is present; hermetic execution is not yet verified."
            } else {
                "No recognized dependency lockfile was found; hermetic execution is not verified."
            }
            .to_owned(),
            Confidence::Low,
            "Repository artifact inventory",
            source,
        ))),
        _ => None,
    }
}
