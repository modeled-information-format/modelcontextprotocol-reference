---
id: 690adfaa-95e0-450f-8ff7-97ac6628e2d8
type: semantic
created: '2026-12-30T01:25:03Z'
modified: '2026-12-31T23:15:00Z'
namespace: specs/mcp-server
diataxis_type: reference
title: "Evidence"
description: "What shows that the template meets each of its requirements."
tags:
  - specs
  - mcp
  - evidence
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/requirements.md
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/mount-content.md
  - type: relates-to
    target: /specs/reference-server/specification-rules.md
  - type: relates-to
    target: /specs/reference-server/design.md
  - type: relates-to
    target: /specs/reference-server/extension-rules.md
---

# Evidence

This page names what shows that each of the [requirements](requirements.md) is met. From a fresh clone, one command
runs all of it and then prints this list:

```bash
just release
```

It is the last of three levels of checks, and takes an hour or more. `just check` and `just gate` run parts of it.

A name such as `core: a_request_that_lacks_metadata_is_refused` is a test, with its crate first. `just check` fails
if a requirement has no row, or if a test or file does not exist.

| Requirement | Evidence |
|---|---|
| 1.1 | `cargo-generate.toml` holds the questions, and `scripts/check-template.sh` checks what the answers lead to |
| 1.2 | `scripts/check-template.sh` |
| 1.3 | `scripts/check-template.sh` |
| 1.4 | `justfile` holds the recipe, which needs no generation |
| 1.5 | `scripts/check-template.sh` makes a project without the sample tools. [Add a tool](../../how-to/add-a-tool.md#delete-the-samples) lists the lines to delete, and [Mount content](../../how-to/mount-content.md) covers the sample files. The steps for the tools were followed by hand on 2026-12-29, and no script repeats them |
| 2.1 | `scripts/features.mjs` |
| 2.2 | `scripts/features.mjs`, `core: a_method_with_no_provider_is_not_found_and_not_advertised` |
| 2.3 | `scripts/features.mjs` |
| 2.4 | `scripts/features.mjs` |
| 2.5 | `scripts/features.mjs` |
| 3.1 | `core: discover_gives_the_version_capabilities_and_identity` |
| 3.2 | `core: another_version_is_refused_and_the_supported_one_is_named`, `core: initialize_is_refused_and_the_supported_version_is_named` |
| 3.3 | `core: a_request_that_lacks_metadata_is_refused` |
| 3.4 | `stdio: what_a_client_can_do_is_forgotten_after_each_request`, `suite: server-stateless` |
| 3.5 | Each part has rows in [Rules of the specification](specification-rules.md): `core: every_result_has_its_type_and_says_how_long_it_counts`, `core: cancelling_a_request_reaches_the_tool`, `core: progress_only_grows_and_ends_with_the_answer`, `core: tools_are_listed_in_order_over_pages_with_caching_hints`, `subscriptions: a_client_hears_what_it_asked_for_and_can_change` |
| 3.6 | `input: the_user_is_asked_in_rounds_and_the_result_is_whole`, `input: a_client_is_never_asked_for_what_it_cannot_show` |
| 3.7 | `input: state_is_refused_unless_it_is_whole_fresh_and_for_this_request` |
| 3.8 | `core: tools_are_listed_in_order_over_pages_with_caching_hints`, `core: each_resource_is_read_by_the_provider_that_owns_it`, `core: each_prompt_comes_from_the_provider_that_lists_it` |
| 3.9 | `tools: a_name_that_the_type_does_not_have_is_refused_at_any_depth`, `tools: a_type_that_would_ignore_a_name_is_refused_at_the_start`. [D23](design.md#decision-log) names three cases that they cannot see |
| 3.10 | `tools: a_long_result_is_refused_for_a_tool_that_reads`, `input: the_user_is_asked_in_rounds_and_the_result_is_whole`, `resources: a_text_and_a_picture_come_back_whole`, `prompts: a_long_prompt_comes_back_whole`, `skills: every_file_is_read_as_the_bytes_that_its_digest_covers` |
| 3.11 | `tools: the_pages_of_a_text_join_to_the_whole`, `tools: the_pages_of_a_list_join_to_the_whole`, `tools: a_change_between_two_pages_is_an_error` |
| 4.1 | `scripts/features.mjs`, `server: a_client_is_served_until_it_leaves`, `server: a_client_is_served_until_the_system_stops_the_program` |
| 4.2 | `server: a_client_is_served_until_it_leaves`, `server: no_log_goes_between_the_messages_to_the_client`, `server: standard_error_may_not_be_the_place_of_the_messages`, `server: a_terminal_is_no_excuse_to_name_standard_output` |
| 4.3 | `server: only_this_computer_is_served_unless_an_option_says_otherwise` |
| 4.4 | `http: only_allowed_hosts_and_origins_are_answered`, `http: health_checks_skip_the_host_and_not_the_origin`, `http: any_web_page_can_read_a_document` |
| 4.5 | `http: a_server_that_others_can_reach_needs_a_decision`, `server: a_start_that_is_not_safe_or_not_possible_says_what_to_do` |
| 4.6 | `auth: the_metadata_names_the_server_and_its_issuers`, `auth: a_claim_that_does_not_fit_is_refused`, `auth: a_signature_that_only_looks_right_is_refused`, `http: only_the_protocol_needs_a_token`, `subscriptions: a_subscription_with_a_token_ends_after_an_hour` |
| 4.7 | `auth: a_missing_scope_is_named`, `http: a_tool_that_is_not_known_to_only_read_counts_as_one_that_writes` |
| 4.8 | `auth: a_token_without_a_user_names_its_client`, `auth: only_access_tokens_count` |
| 4.9 | `http: a_server_that_others_can_reach_needs_a_decision`, `server: a_start_that_is_not_safe_or_not_possible_says_what_to_do` |
| 4.10 | `server: an_extension_is_listed_only_when_it_is_on` |
| 4.11 | `auth: a_token_without_a_user_names_its_client` |
| 5.1 | `server: a_mounted_file_is_a_resource`, `server: a_mounted_prompt_is_filled_in_and_not_logged`, `server: a_client_finds_a_skill_and_reads_its_files` |
| 5.2 | `content: a_read_only_folder_is_enough` |
| 5.3 | `content: a_link_is_refused_and_not_followed`, `content: a_special_file_is_refused`, `content: a_kind_that_is_a_link_is_refused` |
| 5.4 | `server: one_start_names_every_bad_file`, `server: an_option_starts_the_server_without_the_bad_files`, `server: a_bad_prompt_stops_the_server`, `server: a_skill_with_a_link_stops_the_server_or_is_left_out_whole` |
| 5.5 | `scripts/container.sh` builds it from `content.Dockerfile` |
| 5.6 | [Mount content](../../how-to/mount-content.md), checked by eye: `docs/how-to/mount-content.md` |
| 6.1 | `scripts/features.mjs` finds each crate, and [Rules of the specification](specification-rules.md) and [of the extensions](extension-rules.md) name the tests |
| 6.2 | `tasks: a_client_that_takes_no_tasks_gets_none` |
| 6.3 | `tasks: only_the_caller_who_made_a_task_finds_it`, `events-webhook: only_the_owner_can_end_a_subscription` |
| 6.4 | `events: a_poll_gives_what_happened_since_the_last_one`, `events: a_stream_tells_what_happens_and_goes_on_from_a_cursor`, `events-webhook: an_address_gets_signed_events_after_it_agreed`, `scripts/features.mjs` |
| 6.5 | `https: an_address_inside_is_never_connected_to`, `https: only_the_public_internet_is_public`, `https: only_a_safe_connection_counts`, `events-webhook: a_wrong_request_is_refused` |
| 6.6 | `server-card: the_card_says_what_the_server_says`, `server-card: an_identity_or_address_is_refused_when_the_schema_would_refuse_it`, `http: any_web_page_can_read_a_document` |
| 6.7 | `events-webhook: an_address_that_does_not_agree_gets_nothing`, `events-webhook: a_trusted_host_is_not_asked_but_still_checked` |
| 6.8 | `events-webhook: the_signature_is_that_of_standard_webhooks`, `events-webhook: only_a_secret_of_the_right_form_counts` |
| 6.9 | `events: a_request_that_cannot_be_met_says_why`, `events: a_stream_ends_when_the_caller_loses_access`, `events-webhook: only_a_caller_who_may_hear_of_it_can_subscribe`, `events-webhook: nobody_hears_more_once_the_access_is_gone` |
| 6.10 | `server: webhooks_need_authorization`, `server: nobody_can_subscribe_over_standard_input` |
| 6.11 | `tasks: a_task_ends_on_time_and_the_operator_can_allow_less`. An example in `crates/mcpref-tasks/src/task.rs` must not compile |
| 7.1 | `scripts/container.sh` |
| 7.2 | `scripts/container.sh` |
| 7.3 | `https: the_program_holds_the_authorities_that_mozilla_trusts`, `auth: an_added_certificate_makes_a_private_issuer_reachable` |
| 8.1 | `justfile`: `check`, `gate`, which holds `coverage` and fails below 90%, and `release` |
| 8.2 | `scripts/conformance.mjs` |
| 8.3 | `scripts/conformance.mjs`. [Design](design.md#known-gaps-in-the-conformance-suite) lists the scenarios that do not pass |
| 8.4 | `scripts/conformance.mjs` |
| 8.5 | `.github/workflows/ci.yml` and `.github/workflows/release.yml` skip each job while the repository is private |
| 8.6 | `scripts/check-requirements.mjs` reads both pages of rules |
| 9.1 | `core: an_event_is_one_json_object_with_only_the_fields_it_was_given`, `core: the_level_decides_what_is_written`, `server: a_log_level_is_one_of_five`, `server: a_client_is_served_until_it_leaves`, `server: a_change_is_audited_and_private_text_is_in_no_log` |
| 9.2 | `server: no_signal_holds_private_text`, `core: free_text_and_events_from_libraries_are_dropped_at_every_level` |
| 9.3 | `core: a_change_has_a_record_before_and_after`, `core: a_change_is_refused_when_its_first_record_fails`, `core: a_failed_second_record_stops_changes_until_it_is_written`, `tools: each_change_has_a_second_record_however_it_ends`, `tasks: each_change_gets_its_second_record_and_nobody_has_to_ask` |
| 9.4 | `server: writes_need_an_audit_file_that_can_be_used`, `server: a_problem_has_its_own_exit_code_and_a_fix` |
| 9.5 | `http: health_checks_skip_the_host_and_not_the_origin`, `http: only_the_protocol_needs_a_token` |
| 9.6 | `server: nothing_leaves_the_program_until_an_option_says_so` |
| 9.7 | `server: no_signal_holds_private_text`, `core: a_value_that_is_not_valid_is_ignored` |
| 9.8 | `server: an_option_opens_the_metrics`, `server: a_setting_that_is_not_safe_or_not_possible_says_what_to_do` |
| 10.1 | `scripts/check-new.sh` compares the files that changed. For content: `server: a_mounted_file_is_a_resource`, `server: a_mounted_prompt_is_filled_in_and_not_logged`, `server: a_client_finds_a_skill_and_reads_its_files` |
| 10.2 | `scripts/check-new.sh` |
| 10.3 | `tools: a_tool_shows_its_schema_and_all_four_annotations`, `tools: an_argument_that_does_not_fit_is_named` |
| 10.4 | Examples in `crates/mcpref-tools/src/tool.rs` must not compile |
| 10.5 | `server: tools_that_write_start_off`, `tools: a_tool_that_writes_is_off_without_an_audit_log` |
| 10.6 | `tools: a_tool_that_goes_wrong_does_not_stop_the_others`, `tools: a_tool_that_blocks_is_answered_in_time_and_keeps_its_place` |
| 10.7 | `server: every_tool_is_safe`, `testkit: good_tools_pass_and_no_real_change_is_made` |
| 10.8 | `scripts/check-new.sh` compares the files that changed |
| 10.9 | `tools: a_call_over_the_limit_is_told_to_try_again`, `tasks: too_many_tasks_are_refused_and_one_that_blocks_keeps_its_place`, `server: a_subscription_does_not_count_towards_the_limit_on_calls_and_ends_with_the_input`, `conformance: open_streams_do_not_count_towards_the_limit_on_calls` |
