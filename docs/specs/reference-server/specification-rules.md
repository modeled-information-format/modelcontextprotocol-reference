---
id: bee2747c-4c71-4090-83bc-e8950a405e89
type: semantic
created: '2026-12-30T01:25:03Z'
modified: '2026-12-31T23:15:00Z'
namespace: specs/mcp-server
diataxis_type: reference
title: "Rules of the specification"
description: "Each rule that the MCP specification states for a server with the word MUST, and the test that shows it."
tags:
  - specs
  - mcp
  - specification-rules
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/extension-rules.md
  - type: relates-to
    target: /specs/reference-server/evidence.md
  - type: relates-to
    target: /specs/reference-server/design.md
  - type: relates-to
    target: /how-to/ask-the-user.md
---

# Rules of the specification

This page lists what the 2026-07-28 specification and the included extensions demand of a server with the word
"MUST", and the test that shows it. [Rules of the extensions](extension-rules.md) does the same for Events and
Server Cards, and [Evidence](evidence.md) for this project's own requirements.

## How to read it

- `core: discover_gives_the_version_capabilities_and_identity` is a test: first its crate without `mcpref-`, then its
  name. Run one with `just test-single NAME`.
- `suite: server-stateless` is a scenario of the official conformance suite.
- "Does not apply" comes with the reason, and "Known gap" with the date on which the owner accepted it.

`just check` fails if a rule has none of these, or if a test does not exist. `just gate` fails if a scenario did
not pass.

## Where the rules come from

| Source | Version | Sentences with "MUST", "SHALL", or "REQUIRED" |
|---|---|---|
| [Specification](https://modelcontextprotocol.io/specification/2026-07-28) | 2026-07-28, read on 2026-12-29 | 423 |
| [Tasks](https://github.com/modelcontextprotocol/ext-tasks) | `09781e83a0ff` | 40 |
| [Skills](https://github.com/modelcontextprotocol/ext-skills) | `1556add740ce` | 78 |
| [Apps](https://github.com/modelcontextprotocol/ext-apps) | `28501ce9f6db` | 37 |
| [Authorization](https://github.com/modelcontextprotocol/ext-auth) | `7b5b697afaf9` | 10 |

Many sentences say the same thing, so one row can stand for several. A sentence has no row if it speaks only to
clients, hosts, pages in a host, or the servers that give out tokens, or if it explains a word.

## Messages and results

| Rule | Test, or why it does not apply |
|---|---|
| Answer each request with its own ID and a `resultType` | `core: every_result_has_its_type_and_says_how_long_it_counts`, `stdio: older_requests_are_refused_and_the_client_can_go_on` |
| Give an error the ID of its request, a number, and a message | `suite: server-stateless`, `core: a_method_with_no_provider_is_not_found_and_not_advertised`, `stdio: older_requests_are_refused_and_the_client_can_go_on` |
| Use only the error codes of this revision, and none that it retired | `core: each_resource_is_read_by_the_provider_that_owns_it`, `core: another_version_is_refused_and_the_supported_one_is_named`, `http: a_request_without_this_version_is_refused_with_the_code_of_the_specification` |
| Use only a `resultType` of the core or of an extension that is offered | `tasks: a_client_that_takes_no_tasks_gets_none` |
| Do not answer a notification. Over HTTP, say `202` with no body | `http: a_notification_is_taken_without_an_answer_and_a_batch_is_refused` |
| Refuse a body that is not one message | `http: a_notification_is_taken_without_an_answer_and_a_batch_is_refused` |
| Never send a request of the server’s own | `suite: server-stateless`, `input: the_user_is_asked_in_rounds_and_the_result_is_whole` |
| Remember nothing about a client from one request to the next | `stdio: what_a_client_can_do_is_forgotten_after_each_request` |
| Publish schemas that are valid under JSON Schema 2020-12 | `tools: every_schema_is_valid_under_the_version_it_names`. The suite's own scenario [cannot be passed yet](design.md#known-gaps-in-the-conformance-suite) |
| Refuse an unknown dialect, and do not fetch what a `$ref` points to | Does not apply. The server reads no schema from others. It makes its own from Rust types |
| Assume nothing about reserved keys in `_meta` | Does not apply. The server reads only the keys that the specification describes, and passes none on |
| Give a key of your own in `_meta` a valid name | Does not apply. The server adds only keys that the specification names |
| Send trace values in the form of W3C | Does not apply. The server reads them, and sends none to a client |
| Take care when handling icons | Does not apply. The server has no icons |

## Versions and discovery

| Rule | Test, or why it does not apply |
|---|---|
| Answer `server/discover` | `core: discover_gives_the_version_capabilities_and_identity` |
| Refuse another version, and list the one that works | `core: another_version_is_refused_and_the_supported_one_is_named`, `http: a_request_without_this_version_is_refused_with_the_code_of_the_specification` |
| Refuse a request that lacks required metadata with `-32602`, and with `400` over HTTP | `core: a_request_that_lacks_metadata_is_refused`, `http: a_request_without_this_version_is_refused_with_the_code_of_the_specification` |
| Refuse a request that needs what the client cannot do with `-32021`, and with `400` over HTTP | `input: a_client_is_never_asked_for_what_it_cannot_show`, `suite: server-stateless` |
| Give an extension a valid name with a prefix | `core: an_extension_needs_a_name_with_a_prefix` |
| If the client lacks an extension, use the core protocol or refuse | `tasks: a_client_that_takes_no_tasks_gets_none`, `apps: the_server_says_that_it_has_pages_and_a_client_without_them_gets_text` |

## Cancellation and progress

| Rule | Test, or why it does not apply |
|---|---|
| When the server ends a subscription, send `notifications/cancelled` for it, and never for anything else | `subscriptions: a_subscription_ends_with_a_result_when_the_server_is_told_to_stop`, `server: a_subscription_ends_with_a_result_when_the_server_stops` |
| Treat a client that leaves as one that cancels | `http: a_client_that_leaves_cancels_its_request` |
| After a cancel, send nothing more for that request | `stdio: a_cancelled_request_gets_no_answer_and_a_late_cancel_does_no_harm` |
| Take a cancel that comes too late | `stdio: a_cancelled_request_gets_no_answer_and_a_late_cancel_does_no_harm` |
| Let progress only grow | `core: progress_only_grows_and_ends_with_the_answer` |
| Report progress only with the token of a request that runs | `core: a_call_reports_progress_and_knows_who_called`, `core: every_result_has_its_type_and_says_how_long_it_counts` |
| Stop reporting once the answer is sent | `core: progress_only_grows_and_ends_with_the_answer` |

## Questions to the user

| Rule | Test, or why it does not apply |
|---|---|
| Ask only while answering a tool call, a prompt, or a resource | `input: resources_and_prompts_can_ask_too`, `suite: input-required-result-unsupported-methods` |
| Give each question of a request its own key | `input: two_questions_with_one_name_are_an_error` |
| Send at least one question or a state, and only the known kinds of question | `suite: input-required-result-basic-elicitation`, `suite: input-required-result-request-state` |
| Trust no state that comes back, and refuse one that was changed | `input: state_is_refused_unless_it_is_whole_fresh_and_for_this_request` |
| Bind the state to the request and the user | `input: state_is_refused_unless_it_is_whole_fresh_and_for_this_request` |
| Ask only for what the client can show | `input: a_client_is_never_asked_for_what_it_cannot_show` |
| Expect no answer, and take a no | `input: a_user_who_says_no_is_not_asked_again`, `input: an_answer_that_is_missing_or_does_not_fit_is_asked_for_again` |
| Send each form or address with all its parts, and only a valid address | `input: every_way_to_write_a_choice_can_be_shown_and_answered`, `input: a_question_that_cannot_be_shown_is_an_error` |
| Never ask for a password or another secret in a form | Does not apply. No tool here does. [Ask the user](../../how-to/ask-the-user.md) tells the author of a tool |
| Put nothing private and no way in into an address, and check who opens it | Does not apply. The server has no such page. [Ask the user](../../how-to/ask-the-user.md) tells the author of one |
| Keep the credentials of another service away from the client | Does not apply. The server gets none. That is work for the page that an author sends the user to |
| Do not trust who the client says the user is | `auth: a_good_token_names_its_user_and_the_issuer`, `http: a_tool_learns_the_caller` |
| Follow the rules for Sampling | Does not apply. The owner left Sampling out (ADR-003) |

## Subscriptions

| Rule | Test, or why it does not apply |
|---|---|
| Send only the kinds of news that the client asked for | `subscriptions: a_client_hears_what_it_asked_for_and_can_change` |
| Confirm the subscription before anything else | `subscriptions: a_change_while_the_subscription_opens_is_not_lost` |
| Name the subscription in each notification | `subscriptions: a_client_hears_what_it_asked_for_and_can_change`, `subscriptions: one_subscription_ends_and_the_other_goes_on` |

## Standard input and output

| Rule | Test, or why it does not apply |
|---|---|
| Write each message in UTF-8 on one line | `stdio: a_line_break_and_any_letter_stay_in_one_message` |
| Write nothing else to standard output | `server: a_client_is_served_until_it_leaves`, `server: a_problem_has_its_own_exit_code_and_a_fix` |

## Streamable HTTP

| Rule | Test, or why it does not apply |
|---|---|
| Serve one address that takes `POST` | `http: an_older_client_learns_the_version_that_it_needs`, `http: a_client_gets_its_answer_as_json` |
| Answer with JSON or with a stream of events | `http: a_client_gets_its_answer_as_json`, `conformance: events_arrive_on_the_open_answer_until_the_server_stops` |
| Refuse a page from a place that is not allowed with `403` | `http: only_allowed_hosts_and_origins_are_answered`, `http: only_a_page_of_the_server_itself_needs_no_permission` |
| Refuse a header that is missing or differs from the request with `400` and `-32020` | `http: a_request_without_this_version_is_refused_with_the_code_of_the_specification`, `http: headers_cannot_hide_a_tool_that_writes` |
| Answer an unknown method with `404` and `-32601` | `http: a_request_without_this_version_is_refused_with_the_code_of_the_specification` |
| Read a header in Base64 as what it stands for, and compare that | `http: a_header_in_base64_counts_as_what_it_stands_for` |
| Refuse a header that repeats an argument and is wrong, missing, or too much | `http: a_header_in_base64_counts_as_what_it_stands_for`, `http: a_header_that_differs_from_the_argument_is_refused` |
| Do not mind capital letters in the name of a header | `http: a_header_in_base64_counts_as_what_it_stands_for` |
| Offer a tool only if clients would accept its `x-mcp-header` | `tools: a_header_that_clients_would_not_send_is_refused_at_the_start` |
| Pass on headers that are not known | Does not apply. The server passes no request on |
| Keep another transport safe | Does not apply. There are only these two |

## Authorization

| Rule | Test, or why it does not apply |
|---|---|
| Publish where to get a token | `auth: the_metadata_names_the_server_and_its_issuers`, `http: only_the_protocol_needs_a_token` |
| Lead a client there from `401`, or from the usual address | `auth: a_request_without_a_token_learns_where_to_get_one`, `http: only_the_protocol_needs_a_token` |
| Check each token before anything else | `auth: a_claim_that_does_not_fit_is_refused`, `auth: a_signature_that_only_looks_right_is_refused` |
| Accept only a token that was made for this server | `auth: a_claim_that_does_not_fit_is_refused`, `auth: the_operator_can_give_another_audience` |
| Answer with `401`, `403`, or `400`, as the fault asks for | `auth: a_claim_that_does_not_fit_is_refused`, `auth: a_missing_scope_is_named`, `auth: a_request_without_a_token_learns_where_to_get_one` |
| Know that a broader scope includes the narrower one | `auth: a_missing_scope_is_named` |
| Never pass a token on | `http: a_tool_learns_the_caller`. What a tool gets, in `crates/mcpref-core/src/context.rs`, has no place for one |
| Keep tokens secret, and take them only over HTTPS | `server: a_start_that_is_not_safe_or_not_possible_says_what_to_do`, `server: no_signal_holds_private_text` |
| As a proxy, ask the user before passing a sign-in on | Does not apply. The server is no proxy, and signs nobody in |
| Follow the rules for documents about clients | Does not apply. Those are for clients and for the server that gives out tokens |
| Check a token from the two authorization extensions like any other | `auth: a_token_without_a_user_names_its_client`, `auth: only_access_tokens_count` |

## Tools

| Rule | Test, or why it does not apply |
|---|---|
| Say that there are tools, and list them | `core: discover_gives_the_version_capabilities_and_identity`, `core: tools_are_listed_in_order_over_pages_with_caching_hints` |
| Let the list not depend on the connection or on other requests | `core: tools_are_listed_in_order_over_pages_with_caching_hints`, `stdio: what_a_client_can_do_is_forgotten_after_each_request`, `core: every_client_gets_the_same_lists` |
| Return structured data that fits its schema | `tools: structured_data_has_a_schema_and_the_same_json_as_text` |
| Check all arguments | `tools: an_argument_that_does_not_fit_is_named`, `tools: a_name_that_the_type_does_not_have_is_refused_at_any_depth` |
| Control who may call a tool | `http: a_tool_that_is_not_known_to_only_read_counts_as_one_that_writes`, `tools: a_tool_that_writes_is_off_without_an_audit_log` |
| Limit how many calls are made | `tools: a_call_over_the_limit_is_told_to_try_again` |
| Keep what a tool returns within bounds | `tools: a_long_result_is_refused_for_a_tool_that_reads`, `tools: a_tool_that_goes_wrong_does_not_stop_the_others` |

## Resources, prompts, and completion

| Rule | Test, or why it does not apply |
|---|---|
| Say that there are resources, and list them, the same for each connection | `core: each_resource_is_read_by_the_provider_that_owns_it`, `core: every_client_gets_the_same_lists` |
| Use valid addresses, and check each one that a client sends | `resources: only_the_exact_uri_of_a_file_is_read` |
| Refuse an unknown resource with `-32602`, and never with an empty list | `core: each_resource_is_read_by_the_provider_that_owns_it`, `suite: sep-2164-resource-not-found` |
| Encode what is not text | `resources: a_text_and_a_picture_come_back_whole` |
| Serve no file outside the folder | `content: a_link_is_refused_and_not_followed`, `resources: only_the_exact_uri_of_a_file_is_read` |
| Say that there are prompts, and list them, the same for each connection | `core: each_prompt_comes_from_the_provider_that_lists_it`, `core: every_client_gets_the_same_lists` |
| Send pictures, sounds, and resources in a prompt with all their parts | `suite: prompts-get-with-image`, `suite: prompts-get-embedded-resource`. No prompt here has a sound |
| Check what goes into and comes out of a prompt | `prompts: a_value_is_never_read_as_a_template`, `prompts: a_wrong_argument_is_refused_by_name` |
| Say that there is completion | `core: completion_gets_its_values_from_the_owner` |
| Check what a client asks completion for | `core: completion_gets_its_values_from_the_owner` |
| Limit how often a client asks for suggestions | `completion: a_client_that_asks_too_often_waits_and_others_do_not` |
| Suggest nothing that the caller may not know | `resources: a_template_offers_the_values_that_lead_to_a_file`, `prompts: suggestions_belong_to_an_argument` |
| Follow the rules for log messages to a client | Does not apply. The owner left Logging out (ADR-003), and `server-stateless` in the suite checks that none is sent |

## Caching and pages

| Rule | Test, or why it does not apply |
|---|---|
| Say how long a result counts, and for whom | `core: every_result_has_its_type_and_says_how_long_it_counts` |
| Do not let an answer count for longer if it depends on the user | `core: an_answer_reaches_the_request_that_asked_and_no_cache` |
| Say the same on each page of a list | `core: tools_are_listed_in_order_over_pages_with_caching_hints` |
| Do not rely on this to keep others out | `http: a_tool_that_is_not_known_to_only_read_counts_as_one_that_writes`, `core: every_result_has_its_type_and_says_how_long_it_counts` |

## Tasks

| Rule | Test, or why it does not apply |
|---|---|
| Give a task only to a client that says it takes tasks, and refuse others with `-32021` | `tasks: a_client_that_takes_no_tasks_gets_none`, `core: a_task_needs_a_client_that_takes_it_and_a_server_that_has_it` |
| Say `task` for a new task, and `complete` for every other result | `core: each_method_reaches_the_provider_with_the_caller`, `tasks: a_client_that_takes_no_tasks_gets_none` |
| Return a task only once it can be found | `tasks: a_task_goes_on_after_its_call_and_gives_the_result` |
| Give the state of a task, and its result once it is there, also if a tool reports an error | `tasks: a_task_goes_on_after_its_call_and_gives_the_result` |
| Give all open questions of a task | `tasks: the_user_gets_questions_together_and_one_that_is_answered_wrongly_again` |
| Say that a task was cancelled | `tasks: a_task_that_waits_for_the_user_can_be_cancelled` |
| Say `failed` only for an error of the protocol, and give that error | `tasks: a_task_that_breaks_fails_without_its_private_words`, `tasks: a_task_goes_on_after_its_call_and_gives_the_result` |
| Use the key of a question only once in a task | `tasks: two_questions_with_one_key_are_a_fault_and_not_asked`, `tasks: the_user_gets_questions_together_and_one_that_is_answered_wrongly_again` |
| Confirm a reply or a cancel with an empty result | `core: each_method_reaches_the_provider_with_the_caller` |
| Do not use `notifications/cancelled` for a task | Does not apply. A client cancels a task with `tasks/cancel`, and the server cancels none |
| Send no progress or log message for a task on a subscription | Does not apply. A subscription carries no news of tasks at all |
| Refuse an unknown task with `-32602` | `tasks: a_task_says_how_long_it_can_be_read_and_is_gone_after_that` |
| Make the ID of a task impossible to guess | `tasks: the_id_of_a_task_is_random`, `tasks: who_has_the_id_finds_the_task_of_a_caller_without_a_token` |
| Let only its owner use a task | `tasks: only_the_caller_who_made_a_task_finds_it`, `http: a_reply_to_a_task_needs_the_scope_of_its_tool` |
| Refuse a client without tasks that subscribes to the state of one | Known gap, accepted by the owner on 2026-12-29. `rmcp` drops that part of the request before the server sees it. See [the design](design.md#known-gaps-in-the-conformance-suite) |

## Skills

| Rule | Test, or why it does not apply |
|---|---|
| Say that there are skills, and answer the three methods | `core: skills_are_listed_found_by_their_uri_and_read_as_folders` |
| Serve only skills that follow the format, with the name of their folder | `skills: a_skill_with_a_mistake_is_refused_with_the_reason` |
| Show the whole header of `SKILL.md`, unchanged | `skills: a_folder_is_a_skill_with_its_whole_header_and_every_file` |
| List every file of a skill with its size and digest | `skills: a_folder_is_a_skill_with_its_whole_header_and_every_file`, `skills: every_file_is_read_as_the_bytes_that_its_digest_covers` |
| Say `dynamic` for a skill that is made while the server runs | Does not apply. Each skill is read once, at the start |
| Give each result its type, and say how long it counts | `core: skills_are_listed_found_by_their_uri_and_read_as_folders` |
| Refuse an unknown skill or folder with `-32602` | `core: skills_are_listed_found_by_their_uri_and_read_as_folders`, `skills: a_folder_lists_what_is_directly_in_it` |
| Answer for every skill, also for one that is not in the list | `core: skills_are_listed_found_by_their_uri_and_read_as_folders`, `skills: a_skill_inside_another_is_listed_and_is_part_of_the_other` |

## Apps

| Rule | Test, or why it does not apply |
|---|---|
| Serve each page as HTML, under `ui://`, with its own type | `apps: a_client_finds_and_reads_the_pages`, `apps: a_page_has_a_uri_of_its_own_kind` |
| Link a tool only to a page that is there | `apps: a_link_to_a_page_that_nobody_serves_stops_the_server` |
| Return useful text even when there is a page | `apps: the_server_says_that_it_has_pages_and_a_client_without_them_gets_text` |
