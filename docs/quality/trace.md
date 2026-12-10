# Trace of the requirements

`cargo xtask records` writes this file from the requirements in `docs/quality/requirements.md` and the tags that say what shows each: `/// Shows UI-05.` above a test, and `Shows UI-05.` in an entry of `docs/quality/usability.md` or `docs/measurements/`. Do not edit it by hand: `docs/quality/README.md` says how to tag a test.

284 requirements: 279 shown by a test, recorded check or measurement, 5 not.

## UI: the window (design: 2026-10-30-voxa-ui-redesign-design.md)

### UI-01

The window has one top bar holding Open, the study's name and date, the search box, help, theme and a menu; a rail of scans at the left; the pictures in the middle; a panel with the tabs View, Measure, 3D, Labels and Tools at the right; and a bottom line holding the disclaimer and the notices.

- `crates/volsa-app/src/ui/floating/tests.rs::floating_windows_open_over_the_pictures_and_close_with_esc`
- `crates/volsa-app/src/ui/notices/tests.rs::the_area_says_how_many_notices_there_are_when_there_is_more_than_one`
- `crates/volsa-app/src/ui/notices/tests.rs::the_notice_list_shows_every_notice_newest_first_with_dismiss`
- `crates/volsa-app/src/ui/panel/tests.rs::the_panel_shows_the_five_tabs_in_order`
- `crates/volsa-app/src/ui/panel/tests.rs::the_panel_is_at_the_right_and_holds_what_its_tab_asks`
- `crates/volsa-app/src/ui/rail/card_tests.rs::a_card_shows_the_plain_name_and_the_description_beneath`
- `crates/volsa-app/src/ui/rail/tests.rs::scans_come_before_other_files_which_start_closed`
- `crates/volsa-app/src/ui/rail/tests.rs::a_folded_rail_is_a_strip_that_opens_it`
- `crates/volsa-app/src/ui/strip/tests.rs::the_labelled_parts_are_a_tab_of_the_panel_and_not_part_of_the_strip`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::clicking_down_the_tab_finds_everything_it_offers`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::clicking_down_the_tab_finds_everything_it_offers`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::m_opens_the_measure_tab_and_unfolds_the_panel`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::no_window_opens_over_the_rail`
- `crates/volsa-app/src/ui/tabs/scene/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::the_tools_tab_lists_labelling_under_part_of_volsa_and_then_what_was_added`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`
- `crates/volsa-app/src/ui/top/tests.rs::the_top_bar_is_one_line_at_640_wide`
- `crates/volsa-app/src/ui/top/tests.rs::the_open_menu_offers_a_folder_and_a_zip_file_or_dicomdir`
- `crates/volsa-app/src/ui/top/tests.rs::the_theme_button_opens_a_menu_of_the_three_themes_and_each_asks_for_its_own`
- `crates/volsa-app/src/ui/top/tests.rs::the_menu_holds_settings_full_screen_the_log_and_about`

### UI-02

The disclaimer "Volsa is not a medical device and is not for diagnostic use." is on screen, word for word, in every window size from 640×480 up.

- `crates/volsa-app/src/ui/bars/tests.rs::the_disclaimer_is_whole_and_uncovered_in_the_smallest_window_at_twice_the_size`
- `crates/volsa-app/src/ui/notices/tests.rs::a_long_notice_in_a_narrow_window_is_cut_short_beside_the_disclaimer`
- `crates/volsa-app/src/ui/notices/tests.rs::with_no_room_beside_the_disclaimer_the_notice_goes_on_a_line_below_it`
- `crates/volsa-app/src/ui/notices/tests.rs::with_no_notice_the_disclaimer_wraps_in_a_window_too_narrow_for_it`
- `crates/volsa-app/src/ui/theme/tests.rs::the_disclaimer_is_word_for_word`

### UI-03

Every action a person can take is described once, in one list, with its name, other search words, key, place, when it can be used and why not, and what it does.

- `crates/volsa-app/src/ui/access_tests.rs::the_states_walked_reach_the_buttons_that_used_to_be_drawn_by_hand`
- `crates/volsa-app/src/ui/commands/menus.rs::every_menu_has_a_name_a_label_and_a_hint_and_no_two_share_a_name`
- `crates/volsa-app/src/ui/commands/table_tests.rs::an_action_that_cannot_be_used_says_why_in_a_sentence`
- `crates/volsa-app/src/ui/commands/table_tests.rs::the_labelling_entries_say_what_they_do_and_their_texts_match_what_they_are_made_from`
- `crates/volsa-app/src/ui/commands/tests.rs::ids_are_unique`
- `crates/volsa-app/src/ui/commands/tests.rs::no_two_commands_share_a_key`
- `crates/volsa-app/src/ui/commands/tests.rs::every_key_of_0_6_0_still_does_what_it_did`
- `crates/volsa-app/src/ui/commands/tests.rs::every_command_has_a_name_a_label_and_one_other_word`
- `crates/volsa-app/src/ui/commands/tests.rs::an_action_for_some_profiles_is_offered_only_for_them`
- `crates/volsa-app/src/ui/document/tests.rs::saving_a_copy_of_a_pdf_is_an_action_of_the_list_that_asks_for_the_document_open`
- `crates/volsa-app/src/ui/search/box_tests.rs::an_action_that_can_be_used_says_where_it_lives_beneath_its_name`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::the_tab_draws_its_buttons_from_the_list`
- `crates/volsa-app/src/ui/tabs/view/looping_tests.rs::starting_again_after_the_last_slice_is_an_action_of_the_list_that_switches_it`
- `crates/volsa-app/src/ui/tabs/view/looping_tests.rs::the_switch_is_drawn_in_the_words_of_its_name`

### UI-04

Every button, menu item and key reads its name, hint and key from that list; a control not in the list is a test failure.

- `crates/volsa-app/src/ui/access_tests.rs::every_interactive_node_has_a_name`
- `crates/volsa-app/src/ui/access_tests.rs::every_button_in_the_bars_and_tabs_is_a_command_a_menu_or_a_row_named_by_its_item`
- `crates/volsa-app/src/ui/access_tests.rs::the_states_walked_reach_the_buttons_that_used_to_be_drawn_by_hand`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_search_box_is_named_by_the_words_it_shows`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_button_shows_its_label_and_is_named_by_its_name`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_name_that_holds_the_label_is_the_name_alone`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_name_that_lacks_the_label_says_the_label_first`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_mark_with_no_letter_or_digit_is_a_picture_and_the_name_stands_alone`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_button_made_for_the_action_is_named_by_the_words_it_writes`
- `crates/volsa-app/src/ui/commands/button_tests.rs::a_label_that_follows_the_state_keeps_the_name`
- `crates/volsa-app/src/ui/commands/keys_tests.rs::keys_do_nothing_while_a_text_field_has_focus`
- `crates/volsa-app/src/ui/commands/menus.rs::a_screen_reader_calls_a_menu_button_by_a_name_that_holds_the_words_it_writes`
- `crates/volsa-app/src/ui/commands/tests.rs::every_key_of_0_6_0_still_does_what_it_did`
- `crates/volsa-app/src/ui/commands/tests.rs::the_help_lists_every_command_with_a_key`
- `crates/volsa-app/src/ui/commands/tests.rs::a_hint_is_the_name_and_key_then_what_explains_it`
- `crates/volsa-app/src/ui/described_tests.rs::the_top_bar_names_its_buttons_for_a_screen_reader`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::the_tab_draws_its_buttons_from_the_list`
- `crates/volsa-app/src/ui/top/tests.rs::the_open_menu_offers_a_folder_and_a_zip_file_or_dicomdir`
- `crates/volsa-app/src/ui/top/tests.rs::the_menu_holds_settings_full_screen_the_log_and_about`

### UI-05

Search, opened by Ctrl+K, `/` or a click, finds every action by its name and by each of its other words, and finds parts, scans and help topics; Enter runs the chosen action.

- `crates/volsa-app/src/ui/commands/keys_tests.rs::keys_do_nothing_while_a_text_field_has_focus`
- `crates/volsa-app/src/ui/commands/tests.rs::ctrl_k_and_a_slash_open_the_search_and_nothing_else_does`
- `crates/volsa-app/src/ui/keys.rs::once_a_key_asks_for_the_search_the_keys_after_it_in_the_frame_are_not_taken`
- `crates/volsa-app/src/ui/search/box_tests.rs::no_key_is_taken_in_the_pass_after_the_box_opens`
- `crates/volsa-app/src/ui/search/keys_tests.rs::the_box_takes_the_keyboard_while_it_is_open`
- `crates/volsa-app/src/ui/search/keys_tests.rs::arrows_move_and_enter_runs_what_is_chosen`
- `crates/volsa-app/src/ui/search/keys_tests.rs::enter_runs_what_the_text_typed_in_the_same_pass_finds`
- `crates/volsa-app/src/ui/search/keys_tests.rs::escape_closes_the_box_and_does_nothing_else`
- `crates/volsa-app/src/ui/search/keys_tests.rs::clicking_a_result_chooses_it`
- `crates/volsa-app/src/ui/search/modal_tests.rs::a_click_away_from_the_box_closes_it_and_does_not_place_a_point_under_it`
- `crates/volsa-app/src/ui/search/modal_tests.rs::the_box_answers_the_mouse_when_it_is_opened_after_a_click_away`
- `crates/volsa-app/src/ui/search/run_tests.rs::choosing_a_result_does_what_its_kind_does`
- `crates/volsa-app/src/ui/search/run_tests.rs::work_thrown_away_is_asked_about_when_run_from_the_search_as_from_its_button`
- `crates/volsa-app/src/ui/search/tests.rs::every_command_is_found_by_its_name_and_each_of_its_words`
- `crates/volsa-app/src/ui/search/tests.rs::starts_of_words_beat_scattered_letters`
- `crates/volsa-app/src/ui/search/tests.rs::case_and_accents_are_ignored`
- `crates/volsa-app/src/ui/search/tests.rs::the_kinds_of_match_rank_in_the_order_the_design_gives`
- `crates/volsa-app/src/ui/search/tests.rs::parts_and_scans_are_found`
- `crates/volsa-app/src/ui/search/tests.rs::there_are_eight_topics_each_found_by_search`
- `crates/volsa-app/src/ui/search/tests.rs::a_word_of_an_action_that_is_the_query_ranks_with_a_word_of_a_name`
- `crates/volsa-app/src/ui/search/tests.rs::typing_size_offers_the_measuring_tools_before_the_size_of_the_interface`
- `crates/volsa-app/src/ui/top/tests.rs::the_search_box_asks_for_the_search_and_the_results_hang_under_it`

### UI-06

An action that cannot be used now is listed with the reason, and running it posts the reason instead of doing nothing.

- `crates/volsa-app/src/ui/commands/table_tests.rs::every_reason_an_action_cannot_be_used_ends_with_a_full_stop`
- `crates/volsa-app/src/ui/commands/table_tests.rs::the_controls_of_the_pictures_say_why_they_do_nothing_with_no_scan_or_under_a_document`
- `crates/volsa-app/src/ui/commands/table_tests.rs::the_looks_and_sides_of_the_scene_say_why_when_the_scan_has_no_3d_view`
- `crates/volsa-app/src/ui/search/box_tests.rs::an_unavailable_command_is_listed_and_says_why`
- `crates/volsa-app/src/ui/search/run_tests.rs::an_action_not_offered_for_the_scan_shown_says_so`
- `crates/volsa-app/src/ui/search/run_tests.rs::every_action_in_the_list_runs_through_search_without_a_panic`
- `crates/volsa-app/src/ui/tabs/view/numbers_tests.rs::with_no_picture_there_are_no_numbers_to_set_and_the_tab_says_why`

### UI-07

An action that throws work away asks first or can be undone, from any place it is run.

- `crates/volsa-app/src/reducer/annotations_left_tests.rs::clearing_the_measurements_can_still_be_taken_back_after_another_series_is_shown_and_this_one_returns`
- `crates/volsa-app/src/reducer/annotations_left_tests.rs::only_the_last_few_series_are_remembered_and_a_new_export_forgets_them`
- `crates/volsa-app/src/ui/confirm/tests.rs::each_question_says_what_would_be_lost_in_plain_words`
- `crates/volsa-app/src/ui/confirm/tests.rs::nothing_is_asked_where_there_is_nothing_to_throw_away`
- `crates/volsa-app/src/ui/confirm/tests.rs::only_the_button_that_says_so_does_the_deed`
- `crates/volsa-app/src/ui/confirm/tests.rs::keeping_it_esc_and_a_press_outside_leave_everything_as_it_was`
- `crates/volsa-app/src/ui/confirm/tests.rs::the_safe_button_is_in_hand_first_so_that_enter_keeps_the_work`
- `crates/volsa-app/src/ui/confirm/tests.rs::while_a_question_is_open_the_keys_of_the_window_are_not_taken`
- `crates/volsa-app/src/ui/parts/labelling/tests.rs::a_result_kept_for_the_series_is_said_with_show_make_again_and_delete`
- `crates/volsa-app/src/ui/scene/views.rs::the_menu_saves_the_scene_and_offers_each_saved_view_with_a_way_to_forget_it`
- `crates/volsa-app/src/ui/search/run_tests.rs::clearing_the_measurements_through_search_can_be_taken_back`
- `crates/volsa-app/src/ui/search/run_tests.rs::work_thrown_away_is_asked_about_when_run_from_the_search_as_from_its_button`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::clicking_down_the_tab_finds_everything_it_offers`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::labels_of_another_study_are_said_to_be_and_can_be_closed`

### UI-08

Nothing typed into search is kept between runs.

- `crates/volsa-app/src/ui/search/keys_tests.rs::opening_the_box_again_starts_with_nothing_typed`
- `crates/volsa-app/src/ui/search/run_tests.rs::nothing_typed_is_kept`

### UI-09

Scans (every series of pictures of the body, including single images, many-frame series and series Volsa cannot read yet) are listed before all other files; locating images, reports and other documents, and series whose Modality is SC, OT or DOC are in a group "Other files", closed by default.

- `crates/volsa-app/src/naming/modality_tests.rs::only_files_that_are_not_pictures_of_the_body_are_other_files`
- `crates/volsa-app/src/naming/modality_tests.rs::other_files_are_called_by_what_they_are_not_by_a_code`
- `crates/volsa-app/src/naming/modality_tests.rs::objects_that_carry_pixels_but_are_no_picture_of_the_body_are_other_files`
- `crates/volsa-app/src/naming/modality_tests.rs::a_modality_that_only_looks_like_one_of_them_stays_a_scan`
- `crates/volsa-app/src/naming/tests.rs::pages_and_locating_images_are_other_files`
- `crates/volsa-app/src/ui/document/tests.rs::another_kind_of_file_is_named_and_said_to_be_one_volsa_cannot_show`
- `crates/volsa-app/src/ui/document/tests.rs::each_kind_offers_the_tags_of_its_file_and_a_way_to_close`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::documents_are_other_files_after_the_series_and_counted_with_them`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::a_documents_menu_opens_it_or_shows_the_tags_of_its_file`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::the_rows_are_worked_out_again_only_when_what_they_come_from_changes_documents_included`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::the_documents_of_a_study_without_scans_come_last_under_a_heading_that_says_so`
- `crates/volsa-app/src/ui/rail/tests.rs::scans_come_before_other_files_which_start_closed`
- `crates/volsa-app/src/ui/tags/panel/tests.rs::the_tags_of_a_file_named_by_its_entry_are_listed_and_follow_the_entry`

### UI-10

Each scan's card shows a plain name and, beneath it, the scanner's own description unchanged.

- `crates/volsa-app/src/ui/rail/card_tests.rs::a_card_shows_the_plain_name_and_the_description_beneath`
- `crates/volsa-app/src/ui/rail/card_tests.rs::a_long_name_is_cut_and_never_widens_the_rail`

### UI-11

A plain name is made only from what the files say; no weighting is worked out from timings.

- `crates/volsa-app/src/naming/modality_tests.rs::nothing_the_scanner_wrote_outside_the_vocabulary_changes_the_name`
- `crates/volsa-app/src/naming/tests.rs::conflicting_weightings_name_none`
- `crates/volsa-app/src/naming/tests.rs::the_body_part_comes_only_from_its_element`
- `crates/volsa-app/src/naming/tests.rs::unknown_words_never_reach_the_name`
- `crates/volsa-app/src/naming/tests.rs::two_of_t1_t2_and_pd_name_no_weighting_at_all`
- `crates/volsa-app/src/naming/tests.rs::timings_never_name_a_weighting`
- `crates/volsa-app/src/naming/tests.rs::a_body_part_written_as_one_code_is_spelled_out`
- `crates/volsa-app/src/naming/tests.rs::an_unknown_body_part_is_as_written`
- `crates/volsa-app/src/naming/tests.rs::a_star_weighting_is_a_t2_weighting_when_two_are_written`

### UI-12

A series shown as a plain stack, or that cannot be read, carries a mark on its card; its full sentence is in the card's hover text and is posted as a notice when it is opened.

- `crates/volsa-app/src/measuring/tests.rs::a_plain_stack_says_so_in_the_list`
- `crates/volsa-app/src/ui/rail/card_tests.rs::a_faulted_series_has_a_mark_and_no_warning_words_in_the_list`
- `crates/volsa-app/src/ui/rail/open_tests.rs::an_export_of_no_scans_opens_other_files_and_shows_the_first`
- `crates/volsa-app/src/ui/rail/open_tests.rs::opening_a_faulted_series_posts_its_sentence`
- `crates/volsa-app/src/ui/rail/open_tests.rs::a_faulted_series_still_shown_beside_keeps_its_notice`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::a_plain_stacks_measurements_say_so_in_every_line_of_the_saved_table`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::a_plain_stacks_measurements_say_so_in_the_saved_json`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::a_plain_stack_says_so_above_its_measurements`

### UI-13

While patient details are off, the patient's name and identifier appear nowhere in the window, and the card of a scanned page, or of a radiotherapy image or dose, shows an icon instead of a thumbnail.

- `crates/volsa-app/src/documents/mask/tests.rs::the_patients_name_and_identifier_are_replaced_wherever_they_are_written_out`
- `crates/volsa-app/src/documents/mask/tests.rs::only_the_patient_of_the_study_the_document_belongs_to_is_left_out`
- `crates/volsa-app/src/documents/mask/tests.rs::a_document_of_a_study_with_no_scans_leaves_out_everyone_the_export_holds`
- `crates/volsa-app/src/documents/mask/tests.rs::a_name_is_not_found_inside_a_longer_word_nor_are_numbers_taken_apart`
- `crates/volsa-app/src/documents/mask/tests.rs::a_short_or_numeric_identifier_never_changes_a_number`
- `crates/volsa-app/src/documents/mask/tests.rs::a_needle_of_punctuation_alone_is_not_looked_for`
- `crates/volsa-app/src/documents/mask/tests.rs::letters_are_matched_whatever_their_case_in_any_script`
- `crates/volsa-app/src/documents/mask/tests.rs::with_the_details_shown_everything_is_as_written`
- `crates/volsa-app/src/documents/mask/tests.rs::an_item_that_holds_a_name_keeps_its_own_name_and_loses_the_value`
- `crates/volsa-app/src/documents/mask/tests.rs::the_name_a_documents_own_file_gives_is_hidden_when_the_export_names_nobody`
- `crates/volsa-app/src/export.rs::a_saved_picture_and_a_saved_turntable_hold_nothing_but_pixels`
- `crates/volsa-app/src/log/tests.rs::the_log_says_what_happened_and_never_who_it_happened_to`
- `crates/volsa-app/src/reducer/tests.rs::a_skipped_file_is_named_by_its_last_part_whatever_the_folders_it_lies_in_are_called`
- `crates/volsa-app/src/ui/browser/tests.rs::no_small_picture_of_a_page_is_made_while_the_patients_details_are_hidden`
- `crates/volsa-app/src/ui/document/private_tests.rs::a_name_in_a_report_is_hidden_while_details_are_off_and_shown_as_written_while_on`
- `crates/volsa-app/src/ui/document/private_tests.rs::a_title_that_holds_the_name_is_hidden_in_the_header_while_details_are_off`
- `crates/volsa-app/src/ui/document/private_tests.rs::a_report_of_a_study_whose_patient_the_export_does_not_name_still_hides_the_items_that_hold_names`
- `crates/volsa-app/src/ui/document/private_tests.rs::a_report_in_an_export_of_documents_alone_hides_the_name_its_file_gives`
- `crates/volsa-app/src/ui/document/private_tests.rs::a_note_under_the_heading_says_when_something_was_left_out`
- `crates/volsa-app/src/ui/notices/masking_tests.rs::while_the_details_are_hidden_no_notice_names_the_patient_on_the_line_or_in_the_list`
- `crates/volsa-app/src/ui/overlay/tests.rs::the_corners_say_what_is_shown_and_keep_the_patient_out_unless_asked`
- `crates/volsa-app/src/ui/rail/card_icon_tests.rs::pages_show_an_icon_not_a_thumbnail_while_details_are_off`
- `crates/volsa-app/src/ui/rail/card_icon_tests.rs::radiotherapy_images_and_doses_show_an_icon_too_while_details_are_off`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::a_title_that_holds_the_patients_name_is_hidden_on_the_card_in_its_hover_and_to_a_screen_reader`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::the_title_of_a_pdf_in_an_export_of_documents_alone_hides_the_name_its_file_gives`
- `crates/volsa-app/src/ui/rail/whose_tests.rs::the_patients_name_is_nowhere_in_the_rail_while_details_are_off`
- `crates/volsa-app/src/ui/saving/tests.rs::every_name_offered_for_a_saved_file_is_one_of_volsas_own`
- `crates/volsa-app/src/ui/saving/tests.rs::a_saved_picture_of_the_scene_is_the_same_whether_patient_details_are_shown_or_not`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::saved_measurements_hold_nothing_of_the_patient_even_with_the_details_shown`
- `crates/volsa-app/src/ui/tags.rs::the_patients_details_are_hidden_and_cannot_be_searched_for_unless_shown`
- `crates/volsa-dicom/src/document/report_tests.rs::an_item_that_holds_a_persons_name_is_marked_as_one`

### UI-14

When an export holds studies of more than one person, the rail says so and groups the studies by person.

- `crates/volsa-app/src/people.rs::people_are_listed_by_their_newest_study_and_their_studies_newest_first`
- `crates/volsa-app/src/people.rs::studies_are_one_persons_when_their_identifier_and_name_agree`
- `crates/volsa-app/src/people.rs::studies_that_differ_in_identifier_or_name_are_two_peoples`
- `crates/volsa-app/src/ui/rail/whose_tests.rs::two_people_are_said_and_grouped`
- `crates/volsa-app/src/ui/rail/whose_tests.rs::studies_are_listed_newest_first_and_the_undated_last`

### UI-15

The pictures are shown in one of four arrangements chosen from a strip: Slices (1, 2 or 4), Slices + 3D, Planes, 3D.

- `crates/volsa-app/src/pictures.rs::without_a_3d_view_every_arrangement_shows_slices`
- `crates/volsa-app/src/reducer/pictures_tests.rs::each_arrangement_is_chosen_and_shown_as_far_as_the_scan_allows`
- `crates/volsa-app/src/ui/layout/tests.rs::each_arrangement_gives_its_areas`
- `crates/volsa-app/src/ui/strip/tests.rs::the_strip_offers_the_four_arrangements_and_the_viewports_while_the_slices_are_shown`
- `crates/volsa-app/src/ui/strip/tests.rs::the_viewports_are_offered_only_while_the_slices_are_shown`
- `crates/volsa-app/src/ui/strip/tests.rs::an_arrangement_the_scan_cannot_have_is_greyed_and_says_why`
- `crates/volsa-app/src/ui/strip/tests.rs::the_strip_says_which_slice_and_which_volume`
- `crates/volsa-app/src/ui/strip/tests.rs::with_four_viewports_the_others_are_offered_and_four_is_not_asked_for_again`
- `crates/volsa-app/src/ui/strip/tests.rs::the_slice_is_said_only_while_slices_are_in_sight`
- `crates/volsa-app/src/ui/strip/tests.rs::in_a_narrow_strip_each_arrangement_and_viewport_count_can_still_be_chosen`

### UI-16

Volsa opens an export on Slices with the remembered number of viewports (one on a first start), showing the best scan as chosen today; with no such scan, the scan with the most pixels; with no scans, the first of the other files.

- `crates/volsa-app/src/reducer/documents_tests.rs::an_export_of_documents_alone_opens_the_first_of_them`
- `crates/volsa-app/src/reducer/documents_tests.rs::any_series_opens_before_a_document`
- `crates/volsa-app/src/reducer/pictures_tests.rs::an_export_opens_on_slices_with_the_remembered_viewports`
- `crates/volsa-app/src/reducer/pictures_tests.rs::another_export_in_the_same_run_keeps_the_arrangement`
- `crates/volsa-app/src/reducer/pictures_tests.rs::with_no_volume_the_scan_of_the_most_pixels_opens_and_the_scans_come_first_always`
- `crates/volsa-app/src/reducer/scene_tests.rs::a_fresh_scene_is_empty_and_the_window_shows_the_slices`
- `crates/volsa-app/src/reducer/tests.rs::finishing_an_index_with_no_volume_fit_to_open_shows_the_scan_it_holds`
- `crates/volsa-app/src/state.rs::a_fresh_state_is_radiological_and_hides_the_patient`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::an_export_of_documents_alone_opens_other_files_and_shows_the_first`
- `crates/volsa-app/src/ui/rail/open_tests.rs::an_export_of_no_scans_opens_other_files_and_shows_the_first`
- `crates/volsa-app/src/ui/rail/open_tests.rs::an_export_of_pages_opens_other_files_whichever_viewport_is_active`
- `crates/volsa-app/src/ui/rail/open_tests.rs::the_other_file_opened_first_is_the_first_the_rail_lists`

### UI-17

Each scan has a profile, CT, MR or basic, chosen from its Modality.

- `crates/volsa-app/src/profile/tests.rs::the_profile_comes_from_the_modality`
- `crates/volsa-app/src/ui/commands/table_tests.rs::the_ct_windows_are_for_ct_and_the_percentile_presets_for_mr`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::a_ct_scan_offers_brain_soft_tissue_lung_bone_and_auto`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::an_mr_scan_offers_auto_soft_hard`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::a_basic_scan_offers_auto`

### UI-18

For a CT scan the View tab offers the windows brain (W80 L40), soft tissue (W400 L40), lung (W1500 L−600) and bone (W1800 L400), and Auto.

- `crates/volsa-app/src/profile/tests.rs::ct_windows_are_the_common_teaching_values`
- `crates/volsa-app/src/profile/tests.rs::each_ct_window_is_what_the_window_constructor_would_make_of_it`
- `crates/volsa-app/src/ui/commands/table_tests.rs::each_ct_window_is_an_entry_that_says_its_numbers_in_hu`
- `crates/volsa-app/src/ui/commands/table_tests.rs::a_ct_window_is_greyed_with_a_reason_for_a_ct_whose_values_are_not_in_hu`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::a_ct_scan_offers_brain_soft_tissue_lung_bone_and_auto`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::pressing_brain_sets_width_80_level_40_on_the_active_viewport`

### UI-19

The value under the pointer is shown; for a CT scan whose rescale says HU or says nothing, in HU; otherwise with no unit unless the file names one.

- `crates/volsa-app/src/profile/tests.rs::hu_only_for_ct_whose_rescale_says_hu_or_nothing`
- `crates/volsa-app/src/profile/tests.rs::another_profile_never_gets_hu_by_saying_nothing`
- `crates/volsa-app/src/profile/tests.rs::hu_in_a_file_that_is_not_ct_is_only_a_name`
- `crates/volsa-app/src/profile/tests.rs::an_inverted_series_has_no_unit_whatever_its_files_say`
- `crates/volsa-app/src/profile/tests.rs::a_value_that_is_not_a_number_has_no_readout_at_all`
- `crates/volsa-app/src/profile/tests.rs::a_very_small_value_keeps_three_figures_and_at_most_eight_places`
- `crates/volsa-app/src/profile/tests.rs::no_readout_runs_to_a_long_string`
- `crates/volsa-app/src/session/value_tests.rs::a_kept_volume_gives_a_value_with_the_frame_cache_empty_and_no_slice_built`
- `crates/volsa-app/src/session/value_tests.rs::a_decoded_slice_is_read_in_place_and_a_picture_in_colour_has_no_value`
- `crates/volsa-app/src/ui/planes/tests.rs::the_value_under_the_pointer_on_a_plane_is_read_from_the_volume_in_the_scans_unit`
- `crates/volsa-app/src/ui/planes/tests.rs::the_value_is_written_in_the_top_right_corner_of_a_panel_and_nothing_without_one`
- `crates/volsa-app/src/ui/tabs/view/numbers_tests.rs::the_fine_tune_fields_say_hu_when_the_values_are_in_hounsfield_units`
- `crates/volsa-app/src/ui/viewport/tests.rs::the_value_under_the_pointer_is_in_hu_for_ct`
- `crates/volsa-app/src/ui/viewport/tests.rs::a_non_hu_ct_value_has_no_unit`
- `crates/volsa-app/src/ui/viewport/tests.rs::a_value_of_any_other_scan_is_never_in_hu`
- `crates/volsa-app/src/ui/viewport/tests.rs::the_pixel_under_the_pointer_is_found_however_the_picture_is_placed`
- `crates/volsa-app/src/ui/viewport/tests.rs::the_hover_asks_for_the_one_pixel_under_the_pointer_and_only_while_it_is_over_the_picture`
- `crates/volsa-app/src/ui/viewport/tests.rs::the_value_is_written_in_the_bottom_left_corner_while_the_pointer_is_over_the_picture`
- `crates/volsa-dicom/src/header/tests.rs::a_monochrome1_header_is_read_as_inverted`
- `crates/volsa-dicom/src/index/spacing_tests.rs::a_series_whose_first_image_is_monochrome1_says_it_is_inverted`

### UI-20

For an MR scan the View tab offers Auto, Soft and Hard, as 0.6.0 does.

- `crates/volsa-app/src/ui/commands/table_tests.rs::each_brightness_preset_is_an_entry_that_says_what_it_does`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::an_mr_scan_offers_auto_soft_hard`

### UI-21

Patient details are hidden unless "Show patient details" is turned on; the setting starts off in every run.

- `crates/volsa-app/src/prefs/tests.rs::patient_details_start_off_and_are_not_remembered`
- `crates/volsa-app/src/state.rs::a_fresh_state_is_radiological_and_hides_the_patient`
- `crates/volsa-app/src/ui/overlay/tests.rs::the_corners_say_what_is_shown_and_keep_the_patient_out_unless_asked`
- `crates/volsa-app/src/ui/rail/whose_tests.rs::the_patients_name_is_nowhere_in_the_rail_while_details_are_off`

### UI-22

Rulers, angles, regions and markers can be drawn on the slices as well as on the planes and in 3D, as soon as a slice is shown, without waiting for a 3D volume; measurements kept by 0.6.0 still open.

- `crates/volsa-app/src/measuring/tests.rs::a_slice_is_measured_on_once_it_is_shown`
- `crates/volsa-app/src/measuring/tests.rs::a_region_on_a_slice_takes_its_values_from_that_slice`
- `crates/volsa-app/src/measuring/tests.rs::measurements_kept_by_0_6_0_still_open`
- `crates/volsa-app/src/reducer/annotations_tests.rs::a_ruler_can_be_drawn_on_a_slice_before_the_volume_is_ready`
- `crates/volsa-app/src/reducer/annotations_tests.rs::a_scene_started_on_a_series_asks_for_its_annotations`
- `crates/volsa-app/src/ui/viewport/by_keys.rs::an_arrow_moves_a_pixel_and_ten_with_shift_and_enter_places_once`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::a_ruler_is_drawn_with_enter_and_arrows_and_is_the_ruler_the_mouse_draws`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::an_angle_is_three_enters`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::a_region_is_two_enters_and_holds_what_the_slice_holds_inside_it`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::a_marker_is_one_enter_at_the_middle_of_the_slice`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::the_point_begins_where_the_pointer_last_was_and_never_leaves_the_slice`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::a_ruler_too_short_adds_nothing_and_says_so`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::escape_gives_up_a_half_made_ruler_and_keeps_the_point_a_second_escape_leaves_it`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::a_click_never_gives_the_viewport_the_keyboard_so_a_mouse_user_keeps_the_slices_on_the_arrows`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::a_press_of_the_mouse_gives_the_arrows_back_to_the_slices_until_the_next_tab_into_the_viewport`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::up_and_down_move_the_point_not_the_slice_with_a_tool_in_hand_and_the_page_keys_change_the_slice`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::page_down_gives_up_a_half_made_ruler`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::no_key_is_taken_while_the_search_box_or_a_name_field_has_the_keyboard`
- `crates/volsa-app/src/ui/viewport/by_keys_window_tests.rs::an_arrow_moves_the_point_the_way_it_points_on_the_screen_whichever_way_the_picture_is_turned`
- `crates/volsa-app/src/ui/viewport/tools/keyed.rs::an_arrow_never_changes_the_other_coordinate_at_any_edge_or_corner_turned_or_mirrored`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::a_ruler_is_drawn_on_a_slice_from_where_it_is_pressed_to_where_it_is_let_go`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::a_half_drawn_angle_is_dropped_when_the_scan_changes`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::a_half_drawn_angle_is_dropped_when_the_slice_changes_or_escape_is_pressed`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::a_press_on_a_viewport_that_is_not_the_active_one_draws_nothing`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::a_region_drawn_on_a_slice_reads_its_values_once_as_it_is_finished`

### UI-23

A scan with a pixel spacing but no position is measured within the picture and its measurements say they come from the file's pixel spacing.

- `crates/volsa-app/src/annotations/tests.rs::a_marker_on_a_picture_with_no_place_in_the_patient_says_where_it_is_in_the_picture`
- `crates/volsa-app/src/measurements.rs::each_measurement_says_whose_millimetres_it_is_in`
- `crates/volsa-app/src/measuring/tests.rs::a_scan_with_spacing_only_is_measured_within_the_picture`
- `crates/volsa-app/src/reducer/annotations_tests.rs::a_picture_with_a_pixel_spacing_alone_is_measured_in_its_own_millimetres`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::measurements_from_pixel_spacing_say_so_in_the_list_and_the_csv`
- `crates/volsa-app/src/ui/viewport/tools_tests.rs::what_is_measured_is_written_beside_it_on_its_slice_and_says_where_its_millimetres_come_from`

### UI-24

A scan with no pixel spacing is not measured in millimetres, and the tools say why; a detector's spacing alone is never taken as the body's.

- `crates/volsa-app/src/measuring/tests.rs::a_scan_without_spacing_is_not_measured_and_says_why`
- `crates/volsa-app/src/measuring/tests.rs::a_spacing_that_is_not_a_length_above_zero_is_no_scale`
- `crates/volsa-app/src/measuring/tests.rs::slices_of_several_sizes_or_planes_are_not_measured_and_say_why`
- `crates/volsa-app/src/reducer/annotations_tests.rs::a_tool_is_taken_up_only_where_there_is_a_slice_with_a_scale_to_measure_on`
- `crates/volsa-app/src/ui/tabs/measure/slice_tests.rs::a_scan_that_cannot_be_measured_says_why_at_the_top_of_the_tab`
- `crates/volsa-dicom/src/header/tests.rs::a_detectors_spacing_is_not_read_as_the_pixel_spacing`
- `crates/volsa-dicom/src/index/spacing_tests.rs::a_detectors_spacing_alone_is_not_taken_as_the_bodys`

### UI-25

Measurement labels drawn over a picture never overlap one another.

- `crates/volsa-app/src/ui/labels_placed/tests.rs::labels_that_do_not_meet_stay_put`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::crowded_labels_are_moved_apart_with_leaders`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::a_label_stays_inside_its_picture`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::a_label_keeps_clear_of_the_text_already_in_a_corner`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::with_no_clear_place_a_label_is_still_written_inside_the_picture`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::labels_in_one_row_keep_a_space_between_them_so_they_do_not_read_as_one`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::a_moved_region_label_never_covers_its_anchor_and_has_a_line`
- `crates/volsa-app/src/ui/labels_placed/tests.rs::a_label_that_cannot_move_clear_of_its_anchor_stays_where_it_wanted`
- `crates/volsa-app/src/ui/planes/shapes_tests.rs::four_measurements_ending_at_one_point_are_written_apart_each_joined_to_it`
- `crates/volsa-app/src/ui/planes/shapes_tests.rs::words_keep_clear_of_the_writing_in_the_corners`
- `crates/volsa-app/src/ui/planes/shapes_tests.rs::on_a_plane_measurements_are_written_clear_of_the_panels_own_writing`
- `crates/volsa-app/src/ui/scene/tests.rs::the_pictures_own_writing_is_told_to_the_measurements_that_keep_clear_of_it`
- `crates/volsa-app/src/ui/scene/tools.rs::measurements_in_the_scene_are_written_apart_and_clear_of_the_pictures_own_writing`
- `crates/volsa-app/src/ui/viewport/labels_tests.rs::measurements_on_a_slice_are_written_apart_and_clear_of_the_writing_in_its_corners`

### UI-26

The Labels tab shows who made the labels and the model's own check before any part, then an overview by group, then the list of parts.

- `crates/volsa-app/src/ui/tabs/labels/tests.rs::the_labels_tab_says_who_made_them_before_any_part`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::a_failed_check_comes_first_then_who_made_them_then_the_overview_and_then_the_parts`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::the_overview_has_one_row_per_group_with_its_count`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::hiding_a_group_from_its_own_box_in_the_list_sends_group_show`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::clicking_a_group_in_the_overview_scrolls_the_list_to_it`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::the_search_and_the_part_chosen_stay_in_view_while_the_list_scrolls`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::a_group_the_search_hides_is_reached_from_the_overview_by_clearing_the_search`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::clicking_down_the_tab_finds_everything_it_offers`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::with_no_labels_the_tab_says_what_they_are_and_offers_to_open_some_or_to_label_the_scan`
- `crates/volsa-app/src/ui/tabs/labels/tests/short.rs::in_a_short_window_the_list_keeps_room_and_the_fixed_part_scrolls_with_the_check_first`
- `crates/volsa-app/src/ui/tabs/labels/tests/short.rs::in_a_tall_window_nothing_about_the_fixed_part_scrolls`

### UI-27

The Tools tab lists "Label this brain scan" under "Part of Volsa" with its state, progress and stop, and has a section "Added by you" that the plugin system can fill.

- `crates/volsa-app/src/ui/parts/labelling/tests.rs::with_no_labels_open_the_button_and_what_it_will_do_are_the_top_of_the_tool`
- `crates/volsa-app/src/ui/parts/labelling/tests.rs::while_a_run_is_on_the_strip_says_the_stage_and_offers_stop_and_not_the_button`
- `crates/volsa-app/src/ui/search/run_tests.rs::labelling_is_found_by_search_and_runs_as_the_button_does`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::the_tools_tab_lists_labelling_under_part_of_volsa_and_then_what_was_added`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::a_plugin_the_person_added_is_listed_under_added_by_you_and_can_be_removed`

### UI-28

Notices are in one place at the bottom right: the newest, how many, and a list of all with Dismiss.

- `crates/volsa-app/src/ui/access_tests.rs::the_states_walked_reach_the_buttons_that_used_to_be_drawn_by_hand`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::tab_reaches_the_notices_last_and_then_goes_round_to_the_top_bar`
- `crates/volsa-app/src/ui/notices/tests.rs::the_area_says_how_many_notices_there_are_when_there_is_more_than_one`
- `crates/volsa-app/src/ui/notices/tests.rs::the_notice_list_shows_every_notice_newest_first_with_dismiss`
- `crates/volsa-app/src/ui/notices/tests.rs::the_list_closes_with_esc_or_a_click_anywhere_else_and_opens_with_a_click_on_the_area`
- `crates/volsa-app/src/ui/notices/tests.rs::no_notice_is_drawn_red`
- `crates/volsa-app/src/ui/notices/tests.rs::the_list_keeps_off_the_scans_rail_in_a_narrow_window`

### UI-29

Light and dark themes and the system's choice; the pictures stay on black in both; every pair of text and background meets WCAG AA contrast.

- `crates/volsa-app/src/prefs/tests.rs::the_theme_starts_as_the_systems`
- `crates/volsa-app/src/prefs/tests.rs::the_theme_choice_is_remembered`
- `crates/volsa-app/src/prefs/tests.rs::a_theme_that_is_not_one_volsa_has_is_the_systems`
- `crates/volsa-app/src/ui/bars/tests.rs::choosing_a_theme_draws_the_whole_pass_again_in_it`
- `crates/volsa-app/src/ui/capture/tests.rs::a_picture_is_dark_unless_it_asks_for_the_light_theme`
- `crates/volsa-app/src/ui/notices/tests.rs::the_line_and_its_list_read_in_both_themes`
- `crates/volsa-app/src/ui/rail/themes_tests.rs::the_rail_is_on_the_themes_panel_and_every_word_in_it_reads_in_both`
- `crates/volsa-app/src/ui/rail/themes_tests.rs::the_mark_on_a_picture_is_amber_on_dark_in_both_themes`
- `crates/volsa-app/src/ui/search/themes_tests.rs::the_box_and_its_results_read_in_both_themes`
- `crates/volsa-app/src/ui/tabs/themes_tests.rs::every_tab_reads_in_both_themes_with_a_scan_open_and_with_none`
- `crates/volsa-app/src/ui/theme/tests.rs::each_theme_meets_aa_contrast`
- `crates/volsa-app/src/ui/theme/tests.rs::contrast_is_the_ratio_of_luminances_the_wcag_way`
- `crates/volsa-app/src/ui/theme/tests.rs::the_pictures_stay_dark_in_the_light_theme`
- `crates/volsa-app/src/ui/theme/tests.rs::system_follows_the_operating_system_and_light_and_dark_do_not`
- `crates/volsa-app/src/ui/theme/tests.rs::the_window_changes_theme_when_the_choice_does`
- `crates/volsa-app/src/ui/theme/tests.rs::text_in_fields_on_buttons_and_in_selections_reads_in_each_theme`
- `crates/volsa-app/src/ui/theme/tests.rs::the_strip_over_the_pictures_is_drawn_dark_and_reads_on_their_ground_in_both_themes`
- `crates/volsa-app/src/ui/theme/tests.rs::a_focused_field_keeps_an_outline_that_shows_in_each_theme`
- `crates/volsa-app/src/ui/top/tests.rs::the_bar_and_its_menu_read_in_both_themes`

### UI-30

The window works down to 640×480: both side columns fold, and the top bar keeps Open, search and the menu.

- `crates/volsa-app/src/ui/bars/tests.rs::the_disclaimer_is_whole_and_uncovered_in_the_smallest_window_at_twice_the_size`
- `crates/volsa-app/src/ui/panel/tests.rs::the_icons_of_a_folded_panel_fit_in_a_window_as_short_as_the_smallest_at_twice_the_size`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::the_pictures_keep_200_points_in_the_smallest_window`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::an_open_column_shrinks_to_leave_the_pictures_their_room`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::nothing_is_folded_while_the_window_is_still_being_sized_as_it_opens`
- `crates/volsa-app/src/ui/screen/tests.rs::at_640_by_480_both_columns_fold_and_the_top_bar_keeps_open_search_and_the_menu`
- `crates/volsa-app/src/ui/strip/tests.rs::in_a_narrow_strip_each_arrangement_and_viewport_count_can_still_be_chosen`
- `crates/volsa-app/src/ui/tabs/labels/tests/short.rs::in_a_short_window_the_list_keeps_room_and_the_fixed_part_scrolls_with_the_check_first`
- `crates/volsa-app/src/ui/top/tests.rs::the_top_bar_keeps_open_search_and_the_menu_at_640`

### UI-31

On first start the window fits the screen it opens on; F11 enters and leaves full screen; the interface size is chosen in the Settings window, which the menu opens, and remembered.

- `crates/volsa-app/src/prefs/tests.rs::what_is_kept_comes_back_as_it_was`
- `crates/volsa-app/src/prefs/tests.rs::an_interface_size_or_a_share_that_makes_no_sense_is_not_taken`
- `crates/volsa-app/src/ui/commands/tests.rs::every_key_of_0_6_0_still_does_what_it_did`
- `crates/volsa-app/src/ui/screen/tests.rs::a_remembered_size_that_fits_is_taken_and_the_window_left_where_it_is`
- `crates/volsa-app/src/ui/screen/tests.rs::a_remembered_size_too_large_for_the_screen_gives_most_of_it_centred`
- `crates/volsa-app/src/ui/screen/tests.rs::with_nothing_remembered_the_window_takes_most_of_the_screen_centred`
- `crates/volsa-app/src/ui/screen/tests.rs::a_window_on_a_second_screen_is_placed_on_that_screen`
- `crates/volsa-app/src/ui/screen/tests.rs::on_a_screen_too_small_for_the_smallest_window_its_title_bar_stays_on_the_screen`
- `crates/volsa-app/src/ui/settings/tests.rs::choosing_a_size_asks_for_it`

### UI-32

The rail and the tab panel can be dragged wider or narrower and folded, and their widths and folds are remembered.

- `crates/volsa-app/src/prefs/carried_tests.rs::which_columns_are_folded_is_remembered_and_a_file_that_says_nothing_has_them_open`
- `crates/volsa-app/src/prefs/tests.rs::what_is_kept_comes_back_as_it_was`
- `crates/volsa-app/src/prefs/tests.rs::choosing_a_tab_is_remembered`
- `crates/volsa-app/src/ui/panel/tests.rs::a_folded_panel_is_a_strip_of_tab_icons_with_names`
- `crates/volsa-app/src/ui/panel/tests.rs::the_fold_button_folds_the_panel_and_unfolds_it`
- `crates/volsa-app/src/ui/panel/tests.rs::the_panel_is_held_between_260_points_and_two_fifths`
- `crates/volsa-app/src/ui/panel/tests.rs::dragging_the_edge_changes_the_share_as_far_as_the_limits_allow`
- `crates/volsa-app/src/ui/rail/tests.rs::a_folded_rail_is_a_strip_that_opens_it`
- `crates/volsa-app/src/ui/rail/tests.rs::an_open_rail_has_a_button_at_its_top_that_folds_it_as_the_panels_does`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::folds_the_window_made_itself_are_not_kept_as_the_persons`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::in_a_wide_window_the_columns_open_and_fold_only_when_asked`
- `crates/volsa-app/src/ui/screen/tests.rs::choosing_a_tab_is_remembered`
- `crates/volsa-app/src/ui/screen/tests.rs::widths_and_folds_are_remembered`
- `crates/volsa-app/src/ui/screen/tests.rs::a_fold_the_window_made_is_not_remembered_as_the_persons_but_a_persons_is`
- `crates/volsa-app/src/ui/shares/tests.rs::dragging_the_series_list_changes_its_share_as_far_as_the_limits_allow`

### UI-33

Every control, scan card and viewport has a screen-reader name; the hand-drawn ones say what they show.

- `crates/volsa-app/src/ui/access_tests.rs::every_interactive_node_has_a_name`
- `crates/volsa-app/src/ui/access_tests.rs::an_empty_window_says_how_to_begin_in_the_middle_where_a_person_looks`
- `crates/volsa-app/src/ui/access_tests/names.rs::a_card_says_its_name_and_whether_it_is_selected`
- `crates/volsa-app/src/ui/access_tests/names.rs::a_viewport_says_which_slice_it_shows`
- `crates/volsa-app/src/ui/access_tests/names.rs::several_viewports_say_which_one_the_keys_act_on_and_which_are_empty`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_3d_scene_and_the_planes_say_what_they_show`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_handles_on_the_scene_are_named_for_what_they_move`
- `crates/volsa-app/src/ui/access_tests/names.rs::each_measurement_is_named_in_each_of_its_controls`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_fields_of_the_view_tab_say_what_they_set`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_menus_name_what_they_hold`
- `crates/volsa-app/src/ui/access_tests/names.rs::a_document_card_says_its_kind_and_title_and_whether_it_is_open`
- `crates/volsa-app/src/ui/access_tests/names.rs::the_field_of_the_open_search_is_named_by_what_it_says_before_anything_is_typed`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::the_rail_is_walked_with_the_arrow_keys`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::enter_opens_the_card_that_has_the_keyboard`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::a_card_out_of_sight_is_scrolled_to_as_the_arrows_reach_it`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::tab_goes_through_the_top_bar_the_rail_the_pictures_and_the_panel_in_that_order`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::with_the_keyboard_on_a_viewport_the_arrows_step_its_slices_and_it_keeps_the_keyboard`
- `crates/volsa-app/src/ui/access_tests/rail_keys.rs::with_the_keyboard_on_a_button_the_letters_of_the_window_still_work`
- `crates/volsa-app/src/ui/document/lines/tests.rs::a_line_keeps_the_identity_a_screen_reader_knows_it_by_as_the_report_scrolls`
- `crates/volsa-app/src/ui/rail/card_tests.rs::a_card_that_has_the_keyboard_is_ringed_in_the_themes_colour_of_focus`
- `crates/volsa-app/src/ui/shares/tests.rs::a_divider_is_called_what_it_resizes_for_a_screen_reader`
- `crates/volsa-app/src/ui/typing.rs::esc_that_ends_typing_in_a_field_does_not_also_close_a_window_or_act_as_a_key`
- `crates/volsa-app/src/ui/typing.rs::keys_are_not_the_windows_while_a_menu_is_open_and_the_esc_that_closes_it_is_the_menus`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::finishing_a_measurement_posts_the_words_the_list_gives_it_and_the_viewport_says_them`
- `crates/volsa-app/src/ui/viewport/by_keys_tests.rs::the_tool_and_how_to_use_it_are_said_again_when_the_keyboard_comes_back_to_the_viewport`
- `crates/volsa-app/src/ui/welcome.rs::the_middle_of_an_empty_window_says_how_to_begin_and_offers_the_ways_to_open`

### UI-34

A DICOM structured report is listed in Other files and opens as text, headed "Shown as text.

- `crates/volsa-app/src/reducer/documents_tests.rs::opening_a_report_asks_a_worker_to_read_it`
- `crates/volsa-app/src/reducer/documents_tests.rs::choosing_a_scan_closes_the_document`
- `crates/volsa-app/src/ui/document/header_tests.rs::a_title_of_300_characters_in_300_points_leaves_both_buttons_whole_and_clear_of_it`
- `crates/volsa-app/src/ui/document/header_tests.rs::a_short_title_leaves_the_buttons_at_the_right_edge`
- `crates/volsa-app/src/ui/document/lines/tests.rs::a_long_report_lays_out_only_the_lines_in_sight`
- `crates/volsa-app/src/ui/document/lines/tests.rs::a_frame_with_nothing_changed_makes_nothing_again`
- `crates/volsa-app/src/ui/document/tests.rs::opening_a_report_reads_it_on_a_worker_and_shows_its_lines`
- `crates/volsa-app/src/ui/document/tests.rs::the_report_is_headed_as_not_the_reference`
- `crates/volsa-app/src/ui/document/tests.rs::a_cut_short_report_says_so`
- `crates/volsa-app/src/ui/document/tests.rs::lines_are_indented_by_how_deep_they_lie_and_the_text_can_be_selected`
- `crates/volsa-app/src/ui/rail/documents_tests.rs::a_click_on_a_document_opens_it`
- `crates/volsa-app/src/worker/documents/tests.rs::a_report_is_read_on_a_worker_as_its_lines`
- `crates/volsa-app/src/worker/documents/tests.rs::a_report_that_cannot_be_read_is_said_in_the_windows_own_words`
- `crates/volsa-app/src/worker/documents/tests.rs::a_report_read_for_an_export_since_replaced_is_not_reported`
- `crates/volsa-app/src/worker/documents/tests.rs::a_report_is_cleared_of_characters_that_turn_or_hide_text_once_where_it_is_read`
- `crates/volsa-dicom/src/document/report_damage_tests.rs::a_damaged_report_is_an_error_not_a_panic`
- `crates/volsa-dicom/src/document/report_damage_tests.rs::what_is_not_a_report_is_an_error`
- `crates/volsa-dicom/src/document/report_tests.rs::a_report_reads_as_lines_in_its_order`
- `crates/volsa-dicom/src/document/report_tests.rs::a_report_nested_too_deep_is_cut_short_and_says_so`
- `crates/volsa-dicom/src/document/report_tests.rs::a_report_of_too_many_lines_is_cut_short_after_the_last_it_may_hold`
- `crates/volsa-dicom/src/document/report_tests.rs::a_report_of_too_many_characters_is_cut_short_at_the_limit`
- `crates/volsa-dicom/src/document/report_tests.rs::a_line_cut_at_the_character_limit_ends_in_an_ellipsis`
- `crates/volsa-dicom/src/document/tests.rs::a_report_is_listed_as_a_document_not_skipped`
- `crates/volsa-dicom/src/document/tests.rs::images_are_still_indexed_as_before`
- `crates/volsa-dicom/src/document/tests.rs::other_documents_are_named_in_words_where_the_class_is_known`
- `crates/volsa-dicom/src/document/tests.rs::documents_come_in_study_order_then_by_entry_name`

### UI-35

A PDF stored in DICOM is listed and can be saved as a PDF file where the person chooses; Volsa starts no other program.

- `crates/volsa-app/src/reducer/documents_tests.rs::a_pdf_is_saved_by_one_piece_of_work_and_nothing_else`
- `crates/volsa-app/src/ui/document/tests.rs::a_pdf_offers_a_copy_and_starts_no_program`
- `crates/volsa-app/src/ui/document/tests.rs::volsa_has_no_code_that_starts_another_program`
- `crates/volsa-app/src/ui/scene/export/progress/tests.rs::the_window_opens_over_the_pictures_not_the_middle_of_the_whole_window`
- `crates/volsa-app/src/ui/scene/export/progress/tests.rs::esc_stops_the_turntable_and_only_the_window_on_top_hears_it`
- `crates/volsa-app/src/worker/documents/tests.rs::a_pdf_is_written_where_it_was_chosen_and_nowhere_else`
- `crates/volsa-app/src/worker/documents/tests.rs::a_pdf_that_cannot_be_saved_says_why_and_writes_nothing`
- `crates/volsa-dicom/src/document/tests.rs::a_pdf_is_listed_as_a_document`
- `crates/volsa-dicom/src/document/tests.rs::the_pdf_inside_is_given_back_whole`
- `crates/volsa-dicom/src/document/tests.rs::a_pdf_ending_in_a_zero_byte_keeps_it_because_the_file_gives_the_length`

### UI-36

A settings file written by 0.6.0 opens without error and its settings are honoured; 3D views and measurements kept per series are kept.

- `crates/volsa-app/src/annotations/kept.rs::a_file_whose_measurements_are_all_in_the_patients_millimetres_is_written_as_0_6_0_wrote_it`
- `crates/volsa-app/src/measuring/tests.rs::measurements_kept_by_0_6_0_still_open`
- `crates/volsa-app/src/prefs/carried_tests.rs::a_0_6_0_settings_file_opens_with_its_settings`
- `crates/volsa-app/src/prefs/tests.rs::a_0_6_0_column_width_becomes_the_panels`
- `crates/volsa-app/src/ui/screen/folds_tests.rs::the_pictures_keep_200_points_in_the_smallest_window`

### UI-37

Drawing the bars, rail and panel adds no work per frame that grows with the scan's size: with a made-up study of 500 series the rail lays out only the cards in sight, and the search's index is not rebuilt while nothing changes; a recorded measurement shows the frame no slower than 0.6.0's bars and list.

- `crates/volsa-app/src/ui/rail/tests.rs::only_cards_in_sight_are_laid_out`
- `crates/volsa-app/src/ui/rail/tests.rs::the_rows_are_worked_out_again_only_when_what_they_come_from_changes`
- `crates/volsa-app/src/ui/search/box_tests.rs::the_list_is_not_rebuilt_while_nothing_changes`
- `docs/quality/usability.md`: Recorded check: the window's own work per frame (2026-10-31)

### UI-38

No wording on screen says or suggests a finding: no "normal", "abnormal", "lesion" or score.

- `crates/volsa-app/src/ui/help/wording_tests.rs::the_check_catches_each_banned_word_and_lets_the_disclaimer_through`
- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`
- `crates/volsa-app/src/ui/parts/labelling/made_tests.rs::the_models_check_is_said_in_plain_words_with_no_score_on_the_screen`

### UI-39

Help topics on opening an export, finding your scan, brightness, colour (CM-06), measuring and where its millimetres come from, left and right, labels, and what Volsa is not for, are found by search and listed under help.

- `crates/volsa-app/src/ui/help/drawn_tests.rs::the_topics_name_each_control_as_the_window_draws_it`
- `crates/volsa-app/src/ui/help/drawn_tests.rs::the_width_and_level_are_the_boxes_marked_w_and_l_and_not_the_names_a_screen_reader_hears`
- `crates/volsa-app/src/ui/help/open_tests.rs::the_topics_are_listed_above_the_keys_each_closed`
- `crates/volsa-app/src/ui/help/open_tests.rs::a_topic_asked_for_opens_and_is_in_sight_even_in_the_smallest_window`
- `crates/volsa-app/src/ui/help/open_tests.rs::another_topic_asked_for_while_the_help_is_open_is_brought_into_sight_too`
- `crates/volsa-app/src/ui/help/wording_tests.rs::the_measure_topic_says_where_millimetres_come_from`
- `crates/volsa-app/src/ui/help/wording_tests.rs::the_not_for_topic_carries_the_disclaimer_and_sends_worries_to_a_doctor`
- `crates/volsa-app/src/ui/help/wording_tests.rs::the_labels_topic_says_who_makes_labels_and_that_a_passed_check_proves_nothing`
- `crates/volsa-app/src/ui/help/wording_tests.rs::the_sides_topic_names_the_buttons_of_the_3d_tab_as_they_say_it`
- `crates/volsa-app/src/ui/help/wording_tests.rs::the_mouse_and_the_topics_call_the_second_number_of_the_window_its_level`
- `crates/volsa-app/src/ui/help/wording_tests.rs::every_topic_has_a_title_some_words_and_at_most_six_short_sentences`
- `crates/volsa-app/src/ui/help/wording_tests.rs::every_word_of_the_trade_is_explained_in_its_sentence_or_left_out`
- `crates/volsa-app/src/ui/search/run_tests.rs::choosing_a_result_does_what_its_kind_does`
- `crates/volsa-app/src/ui/search/tests.rs::there_are_eight_topics_each_found_by_search`

### UI-40

A DICOM file whose sequences nest more than 64 deep is not given to the DICOM library: indexing lists it, by its own name and with the reason "nested too deeply to read safely", in a warning naming each file not read, and the rest of the export opens; opened whole (for its pictures, its tags, its report or its PDF), it is refused with that reason.

- `crates/volsa-app/src/reducer/tests.rs::files_refused_unread_are_one_warning_that_says_why_each_was`
- `crates/volsa-app/src/worker/pool.rs::work_runs_on_threads_with_room_for_eight_mebibytes_of_stack`
- `crates/volsa-app/src/worker/post.rs::a_folder_with_a_file_nested_too_deeply_lists_it_and_opens_the_rest`
- `crates/volsa-app/src/worker/post.rs::a_lone_file_nested_too_deeply_says_why_it_was_not_opened`
- `crates/volsa-dicom/src/nesting/tests.rs::deep_nesting_written_any_way_is_refused_by_a_header_read`
- `crates/volsa-dicom/src/nesting/tests.rs::deep_nesting_written_any_way_is_refused_when_a_file_is_read_whole`
- `crates/volsa-dicom/src/nesting/tests.rs::nesting_one_past_the_limit_is_refused`
- `crates/volsa-dicom/src/nesting/tests.rs::nesting_as_deep_as_the_limit_reads_like_any_other_file`
- `crates/volsa-dicom/src/nesting/tests.rs::nesting_after_the_pixels_is_refused_when_the_whole_file_is_read`
- `crates/volsa-dicom/src/nesting/tests.rs::nesting_that_begins_past_the_first_read_is_still_refused`
- `crates/volsa-dicom/src/nesting/tests.rs::a_deflated_file_is_inflated_as_the_library_would_and_refused`
- `crates/volsa-dicom/src/nesting/tests.rs::many_sequences_side_by_side_are_not_deep`
- `crates/volsa-dicom/src/nesting/tests.rs::a_deep_file_cut_short_anywhere_is_read_safely_and_refused_once_past_the_limit`
- `crates/volsa-dicom/src/nesting/tests.rs::an_index_lists_a_refused_file_with_why_and_reads_the_rest`
- `crates/volsa-dicom/src/nesting/tests.rs::a_refused_file_in_a_folder_is_listed_and_the_rest_of_the_folder_opens`
- `crates/volsa-dicom/src/nesting/tests.rs::a_refused_file_in_a_zip_is_listed_and_the_rest_of_the_zip_opens`

### UI-41

What a person reads about Volsa outside its window (the README, which is a short front page; the README.txt in the zip; and the user guide published on GitHub Pages, an mdBook built from `book/`) says what Volsa is for in the words of `docs/intended-use.md`, holds no wording that suggests a finding, and leads nowhere broken: every page of the guide is in its table of contents, every link between its pages and every file it includes is there, and every link into the repository or to the guide leads to a file or a page.

- `crates/volsa-app/src/ui/help/wording_tests.rs::no_document_a_person_reads_suggests_a_finding`
- `xtask/src/book_tests.rs::every_link_of_the_guide_leads_to_a_page_or_a_file_of_the_repository`
- `xtask/src/book_tests.rs::a_link_that_leads_nowhere_is_caught_whichever_way_it_is_written`
- `xtask/src/book_tests.rs::every_page_is_in_the_table_of_contents_and_every_entry_is_a_page`
- `xtask/src/book_tests.rs::the_page_on_what_volsa_is_for_is_the_intended_use_page_itself`
- `xtask/src/book_tests.rs::book_toml_holds_only_keys_mdbook_knows_and_publishes_under_volsa`
- `xtask/src/book_tests.rs::every_link_of_the_readme_the_package_readme_and_contributing_leads_somewhere`
- `xtask/src/dist/words_tests.rs::the_package_readme_says_what_volsa_is_for_as_the_page_on_it_does`

## LS: very large scans (design: 2026-10-30-voxa-large-scans-design.md)

### LS-01

A series' decoded values are held at most once in ordinary memory; no 32-bit copy is kept beside a 16-bit one.

- `crates/volsa-app/src/session/tests.rs::a_series_shown_in_3d_is_held_once_and_its_slices_are_read_from_the_volume`
- `crates/volsa-app/src/worker/device_tests.rs::a_volume_the_card_can_hold_has_no_copy_made_for_it`
- `crates/volsa-app/src/worker/once_tests.rs::building_a_volume_keeps_no_second_copy`

### LS-02

Every value read from a series held in 16 bits equals, to the bit, the value 0.6.0's decoding gives, for unsigned, signed, 8-bit and rescaled values; a series that cannot be held so exactly is held in 32 bits.

- `crates/volsa-app/src/worker/held/tests.rs::a_ct_series_is_held_at_sixteen_bits_and_reads_its_hounsfield_numbers`
- `crates/volsa-app/src/worker/held/tests.rs::a_series_whose_files_differ_in_rescale_is_held_in_thirty_two_bits_with_the_same_values`
- `crates/volsa-app/src/worker/held/tests.rs::a_monochrome1_series_is_held_in_thirty_two_bits`
- `crates/volsa-dicom/src/decode/stored_tests.rs::stored_ct_values_read_as_their_hounsfield_numbers`
- `crates/volsa-dicom/src/decode/stored_tests.rs::signed_values_read_below_zero`
- `crates/volsa-dicom/src/decode/stored_tests.rs::a_fractional_slope_and_intercept_read_as_the_ordinary_decoding_does`
- `crates/volsa-dicom/src/decode/stored_tests.rs::bits_above_bits_stored_are_ignored`
- `crates/volsa-dicom/src/decode/stored_tests.rs::a_signed_twelve_bit_sample_is_sign_extended`
- `crates/volsa-dicom/src/decode/stored_tests.rs::eight_bit_samples_are_read_unsigned_and_signed`
- `crates/volsa-dicom/src/decode/stored_tests.rs::each_frame_of_a_many_frame_file_has_its_own_rescale`
- `crates/volsa-dicom/src/decode/stored_tests.rs::monochrome1_and_a_slope_of_zero_are_read_as_numbers`

### LS-03

Building a volume never holds every decoded slice beside the volume; the peak while building is within B5 and B6.

- `crates/volsa-app/src/worker/once_tests.rs::building_a_volume_keeps_no_second_copy`
- `docs/measurements/2026-10-30-large-scans.md`: Measurements: very large scans

### LS-04

No thread but the window's hands work to the window's graphics card; resizing the window while a volume loads never stops Volsa (B12).

- `crates/volsa-app/src/worker/device_tests.rs::a_volume_is_still_made_and_reported_when_the_windows_device_is_lost`
- `crates/volsa-render/src/offscreen_scene/held_tests.rs::paced_hand_over_finishes_in_steps`

### LS-05

A picture read back from the card is copied a row at a time (B9).

- `crates/volsa-render/src/gpu/tests.rs::rows_are_copied_without_their_padding`
- `crates/volsa-render/src/gpu/tests.rs::only_the_whole_rows_held_are_copied`

### LS-06

A slice's preset windows are worked out when it is shown, not when it is decoded for a volume, and are the same windows as 0.6.0's.

- `crates/volsa-app/src/session/shown_tests.rs::the_windows_of_a_slice_shown_from_a_held_series_become_known`
- `crates/volsa-app/src/worker/shown/tests.rs::a_held_series_reports_windows_for_the_slice_shown`

### LS-07

A series longer than the card's largest 3D side is drawn in full detail from up to four slabs; a picture or plane across a slab boundary equals one drawn from a single texture to within one grey level, and the slabs keep the series' order and orientation.

- `crates/volsa-render/src/offscreen_scene/slab_tests.rs::the_room_given_makes_three_slabs`
- `crates/volsa-render/src/offscreen_scene/slab_tests.rs::no_seam_where_slabs_meet_and_the_bead_is_where_it_was`
- `crates/volsa-render/src/offscreen_scene/slab_tests.rs::the_blocks_of_largest_values_are_the_same_in_slabs`

### LS-08

The window's device asks for the card's own largest 3D side and buffer, and for 16-bit normalised textures where offered.

- `crates/volsa-app/src/device.rs::the_window_sets_memory_aside_in_small_blocks_on_a_card_and_as_wgpu_does_on_software_graphics`
- `crates/volsa-app/src/device.rs::the_cards_own_longest_side_and_largest_buffer_are_asked_for`
- `crates/volsa-render/src/gpu/tests.rs::every_device_is_asked_to_set_memory_aside_in_small_blocks`

### LS-09

The card holds 16-bit values as stored where it can, and otherwise as 16-bit floats converted a slab at a time.

- `crates/volsa-render/src/offscreen_scene/held_tests.rs::a_held_ct_draws_as_the_old_volume_did`
- `crates/volsa-render/src/upload/tests.rs::signed_values_are_moved_up_by_half_the_range`
- `crates/volsa-render/src/upload/tests.rs::smallest_and_span_turn_a_texel_back_into_its_value`
- `crates/volsa-render/src/upload/tests.rs::values_held_as_floats_are_mapped_from_their_smallest_to_their_largest`

### LS-10

A series is drawn at reduced detail only when it fits neither four slabs nor the room the card has, and the 3D view then says so.

- `crates/volsa-app/src/ui/scene/captions/tests.rs::a_reduced_volume_says_by_how_much`
- `crates/volsa-app/src/worker/volume_tests.rs::a_volume_the_card_cannot_hold_whole_is_halved_for_it_and_kept_whole`
- `crates/volsa-render/src/upload/tests.rs::card_room_halves_only_when_four_slabs_and_its_room_cannot_hold_the_series`

### LS-11

For a series of more than 256 slices a preview is drawn first and labelled as one with how far loading has got; while it is drawn nothing is measured or picked in 3D and no plane view is drawn from it; the full volume replaces it when all of it is on the card.

- `crates/volsa-app/src/reducer/scene_preview_tests.rs::a_preview_is_drawn_only_while_its_series_builds`
- `crates/volsa-app/src/reducer/scene_preview_tests.rs::a_camera_moved_on_the_preview_stays_where_it_was_put`
- `crates/volsa-app/src/reducer/scene_preview_tests.rs::nothing_is_measured_on_a_preview`
- `crates/volsa-app/src/ui/scene/captions/tests.rs::a_preview_is_drawn_while_the_volume_builds_and_says_how_far_it_has_got`
- `crates/volsa-app/src/worker/held/tests.rs::a_long_series_reports_a_preview_before_its_volume_and_the_volume_is_still_exact`
- `crates/volsa-app/src/worker/held/tests.rs::a_series_of_256_slices_or_fewer_reports_no_preview`
- `docs/measurements/2026-10-30-large-scans.md`: Measurements: very large scans

### LS-12

The slice on screen is decoded before any other slice of its series.

- `crates/volsa-app/src/worker/held/tests.rs::a_slice_a_viewport_asks_for_is_decoded_while_every_building_thread_is_busy`
- `crates/volsa-app/src/worker/once_tests.rs::while_a_volume_is_wanted_the_viewport_decodes_only_the_slice_it_shows`

### LS-13

Indexing reads files' headers on several threads and gives the same index as 0.6.0.

- `crates/volsa-dicom/src/index/threads_tests.rs::an_index_read_on_several_threads_is_the_same_index`
- `crates/volsa-dicom/src/index/threads_tests.rs::a_file_that_cannot_be_read_stops_the_index_with_its_error`

### LS-14

The decoded values held in ordinary memory stay within the budget (default 2 GiB or a quarter of the computer's memory, whichever is less) plus one slab (B13); on an integrated card, together with the card's copy.

- `crates/volsa-app/src/budget/tests.rs::the_default_budget_is_two_gigabytes_or_a_quarter_of_memory`
- `crates/volsa-app/src/budget/tests.rs::a_budget_set_is_taken_in_mebibytes_and_none_is_the_default`
- `crates/volsa-app/src/budget/tests.rs::the_frame_cache_gets_what_the_volume_leaves_and_never_less_than_its_floor`
- `crates/volsa-app/src/budget/tests.rs::on_an_integrated_card_the_cards_copy_counts`
- `crates/volsa-app/src/prefs/tests.rs::a_preferences_file_without_a_budget_takes_the_default`
- `crates/volsa-app/src/prefs/tests.rs::a_budget_out_of_range_is_held_within_it`
- `crates/volsa-app/src/prefs/tests.rs::a_budget_set_by_hand_is_kept_when_the_rest_is_saved`
- `crates/volsa-app/src/worker/held/spill_tests.rs::a_series_past_the_budget_spills_and_reads_the_same_values`
- `crates/volsa-app/src/worker/volume_tests.rs::a_kept_volume_leaves_the_frame_cache_what_the_budget_has_over`

### LS-15

The spill file is used only past the budget, lives in Volsa's local folder, is opened by Volsa alone, holds no names or tags, and is deleted when its volume gives way, when Volsa closes, and at the next start after a stop.

- `crates/volsa-app/src/spill/tests.rs::a_slab_put_away_comes_back_the_same`
- `crates/volsa-app/src/spill/tests.rs::the_file_holds_the_slabs_and_nothing_else`
- `crates/volsa-app/src/spill/tests.rs::the_file_is_deleted_when_its_volume_goes`
- `crates/volsa-app/src/spill/tests.rs::leftovers_are_deleted_at_start`
- `crates/volsa-app/src/spill/tests.rs::the_file_cannot_be_opened_by_another_program_while_volsa_has_it`
- `crates/volsa-app/src/spill/tests.rs::a_spill_file_cannot_be_made_where_the_folder_is_a_file`
- `crates/volsa-app/src/worker/held/spill_tests.rs::a_series_within_the_budget_never_spills`
- `crates/volsa-core/src/held/away_tests.rs::a_slab_put_away_comes_back_the_same`
- `crates/volsa-core/src/held/away_tests.rs::the_slab_read_least_lately_is_put_away_first`
- `crates/volsa-core/src/held/away_tests.rs::a_slab_not_yet_whole_is_not_put_away`
- `crates/volsa-core/src/held/away_tests.rs::a_slab_that_cannot_come_back_reads_as_missing`
- `crates/volsa-core/src/held/away_tests.rs::a_store_that_cannot_take_a_slab_leaves_it_in_memory`
- `crates/volsa-core/src/held/away_tests.rs::counting_and_reading_never_wait_for_a_slab_going_to_disk`
- `crates/volsa-core/src/held/away_tests.rs::reading_a_slice_or_a_slab_put_away_reads_the_disk_and_leaves_it_there`
- `crates/volsa-core/src/held/away_tests.rs::a_value_read_in_place_leaves_its_slab_away`
- `crates/volsa-core/src/held/away_tests.rs::a_volume_read_in_place_as_a_grid_gives_its_own_values_and_brings_nothing_back`
- `crates/volsa-render/src/offscreen_scene/held_tests.rs::a_hand_over_given_up_lets_its_volume_go`

### LS-16

Before building a volume Volsa checks that Windows can still promise the memory it will hold (the values, or at most the budget and one slab), and says in a sentence when it cannot instead of failing.

- `crates/volsa-app/src/worker/held/memory_tests.rs::too_little_memory_refuses_the_build_in_a_sentence`
- `crates/volsa-app/src/worker/held/memory_tests.rs::a_series_past_the_budget_is_not_refused_for_its_size`
- `crates/volsa-app/src/worker/held/spill_tests.rs::when_the_spill_file_cannot_be_made_the_volume_stays_and_a_notice_says_so`

### LS-17

Opening a stored zip takes no more than 1.2 times as long as the same files in a folder, and a compressed zip no more than 1.5 times (B10).

- `docs/measurements/2026-10-30-large-scans.md`: Measurements: very large scans

### LS-18

Labelling's input is made from the held volume for the run only, and can be a range of slices.

- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_says_its_stages_in_order_then_brings_back_its_parts_and_who_made_them`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_card_without_room_gives_way_to_the_processor_and_the_result_says_so`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_card_that_stops_answering_is_said_and_is_not_tried_again`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_card_without_room_that_gives_way_to_another_card_is_said`
- `crates/volsa-app/src/worker/labelling_tests.rs::scores_that_do_not_fit_on_the_card_are_made_on_the_processor_and_it_is_said`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_stopped_after_its_first_stages_says_and_keeps_nothing_more`
- `crates/volsa-app/src/worker/labelling_tests.rs::labels_given_up_during_a_run_take_its_result_with_them`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_network_that_panics_fails_its_run_and_the_next_run_works`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_network_that_fails_in_its_own_words_is_said_in_plain_words_and_nothing_else_is_tried`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_whose_series_gives_way_to_another_in_the_store_is_over_and_says_once_that_the_scan_changed`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_whose_volume_is_made_again_for_its_series_is_over_and_says_once_that_the_scan_changed`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_that_was_stopped_says_nothing_when_its_volume_goes_after`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_holds_the_turn_from_its_start_to_its_end`
- `crates/volsa-app/src/worker/labelling_tests.rs::a_run_asked_for_after_a_stopped_one_has_no_network_open_beside_the_stopped_ones`

### LS-19

The smooth planes' curve is not worked out on the processor for a series past the budget, and the person is told why.

- `crates/volsa-app/src/worker/held/memory_tests.rs::the_processors_curve_is_refused_past_the_budget`
- `crates/volsa-app/src/worker/volume_tests.rs::no_curve_is_worked_out_for_a_volume_the_card_holds_in_slabs`
- `crates/volsa-render/src/offscreen_scene/slab_tests.rs::a_volume_in_slabs_has_no_curve_made_on_the_device`

### LS-20

The budgets of section 4 are measured with `measure_big` and `volsa.exe` on the made-up studies, and the results recorded.

- `docs/measurements/2026-10-30-large-scans.md`: Measurements: very large scans

### LS-21

A slice of the series in the 3D view, grey and of one volume, is drawn from that volume where the graphics card already holds it whole (not halved to fit, not a preview, not of another series), as the plane views draw theirs: stepping through or playing the slices decodes, copies and uploads nothing, and the picture is the one the plane views draw of the same plane.

- `crates/volsa-render/src/offscreen_scene/plane_tests.rs::a_plane_given_in_the_patient_is_drawn_as_the_same_plane_given_as_a_view`

## KF: what Volsa keeps between runs (code review of 9 November 2026)

### KF-01

The measurements kept for a series are never written over before they have been read: a list changed while they were being read is written only once they have come, with them before its own, numbered on from theirs, at every step that can be undone.

- `crates/volsa-app/src/annotations/awaited.rs::what_was_measured_before_the_kept_ones_came_is_put_after_them_and_numbered_on`
- `crates/volsa-app/src/reducer/annotations_awaited_tests.rs::a_measurement_made_before_the_kept_ones_are_read_waits_for_them_and_is_written_with_them`
- `crates/volsa-app/src/reducer/annotations_awaited_tests.rs::a_series_left_before_its_kept_measurements_were_read_has_them_put_with_its_own_when_they_are`

### KF-02

A file of saved views that cannot be read is put aside under another name before a new one is written; it is never written over.

- `crates/volsa-app/src/settings.rs::a_file_that_cannot_be_read_holds_nothing_and_is_put_aside_not_written_over`
- `crates/volsa-app/src/settings.rs::a_file_that_is_not_even_text_is_put_aside_too`

### KF-03

The measurements' file is never written in a form Volsa cannot read back: a value that is not a finite number is left out of a region's statistics, and a list holding one is not written and is said not to have been.

- `crates/volsa-app/src/annotations/kept.rs::a_list_with_a_value_that_is_not_a_number_is_not_written_and_the_file_stays_readable`
- `crates/volsa-volume/src/measure/tests.rs::values_that_are_not_finite_numbers_are_left_out_of_a_region`

### KF-04

Of two saves of one series the later is the one left in the file; a save of another series never leaves this series' out.

- `crates/volsa-app/src/worker/newest.rs::of_two_writes_of_one_series_the_later_is_the_one_left`
- `crates/volsa-app/src/worker/newest.rs::a_later_write_of_another_series_does_not_leave_this_ones_out`

### KF-05

Every file Volsa keeps between runs (saved views, measurements, preferences, what was chosen for labelling, where each series was left) is read and written by one rule, kept in one place: a file that is missing holds nothing; one that cannot be read holds nothing, is left alone, and is put aside under its own name with `.unread` after it before another is written in its place; a file is written beside itself and moved over the old one.

- `crates/volsa-app/src/kept_file.rs::every_kind_of_file_that_cannot_be_read_is_left_alone_then_put_aside_when_written_over`
- `crates/volsa-app/src/kept_file.rs::each_of_the_five_kept_files_puts_one_it_cannot_read_aside_before_writing_another`

## SF: not stopping or standing still on large or unusual files (code review of 9 November 2026)

### SF-01

Where textures are made on the graphics card and filled, a card with no room for one is answered by giving up what was made and saying so to the caller, never by stopping Volsa; a mistake of the program's own made with room to spare still stops it, and what follows a lost device stops nothing.

- `crates/volsa-render/src/lost/tests.rs::a_watch_for_room_says_nothing_ran_out_when_nothing_did`
- `crates/volsa-render/src/lost/tests.rs::a_mistake_made_with_room_to_spare_still_stops_the_program_where_the_watch_ends`
- `crates/volsa-render/src/lost/tests.rs::on_a_lost_device_a_watch_for_room_says_nothing_was_made_and_stops_nothing`

### SF-02

Whether a scan is too thin or too large to label is decided from its sizes and its place alone, before the 32-bit copy a run is given is made; memory that is not to be had for that copy is refused, not fatal.

- `crates/volsa-segment/src/prepare/thin_tests.rs::whether_a_scan_fits_is_known_from_its_sizes_without_reading_a_value_and_as_prepare_says`

### SF-03

A file of many frames is read and parsed once for the volume built from it, however many slabs the volume is filled in.

- `crates/volsa-app/src/worker/opened.rs::a_volume_built_from_a_file_of_many_frames_reads_it_once_however_many_slabs_it_fills`

### SF-04

Pairing the left and right parts of a label set takes work in proportion to the number of parts, up to the 65,535 a set may have.

- `crates/volsa-labels/src/find_tests.rs::a_second_part_of_the_same_name_and_side_starts_a_pair_of_its_own_and_sides_fill_in_order`
- `crates/volsa-labels/src/find_tests.rs::a_set_with_as_many_parts_as_a_set_may_have_is_paired_without_a_wait`

### SF-05

Memory for a label file's values is asked for in a way that can be refused; a header that claims more than can be had is a file too large.

Not shown by a test, recorded check or measurement: its Notes say whether it is shown another way, such as by reading, or is not yet met.

## SW: showing what is there (code review of 9 November 2026)

### SW-01

When the reading of an export ends, the slices of every series a viewport shows are asked for again, so a series chosen while it was being read is shown without being scrolled.

- `crates/volsa-app/src/reducer/tests.rs::finishing_the_index_opens_the_most_detailed_series_once`

### SW-02

A measurement begun in a plane view is given up when that view shows another layer; every point of a measurement made there lies in one layer.

- `crates/volsa-app/src/ui/planes/layer_tests.rs::an_angle_begun_on_one_layer_is_given_up_when_the_panel_shows_another`
- `crates/volsa-app/src/ui/planes/layer_tests.rs::a_ruler_or_a_region_held_while_the_layer_changes_is_not_finished_on_the_new_layer`

### SW-03

A region is drawn in a plane view along its own two half-widths, whichever way the view's sides run.

- `crates/volsa-app/src/ui/planes/layer_tests.rs::a_region_is_drawn_along_its_own_half_widths_however_the_panel_is_turned`

### SW-04

The tags window never lists a file of an export that is no longer the one open: a file named for it is let go of when another export is opened.

- `crates/volsa-app/src/ui/tags/panel/tests.rs::a_file_named_for_the_window_is_let_go_of_when_another_export_is_opened`

### SW-05

Once a volume is on the graphics card, by whichever way it was put there, it is the volume that is drawn and not the preview before it.

Not shown by a test, recorded check or measurement: its Notes say whether it is shown another way, such as by reading, or is not yet met.

### SW-06

The window is not changed by a drag until the slice shown has given its own; the automatic window is then still taken.

- `crates/volsa-app/src/reducer/window_tests.rs::a_window_dragged_before_the_slice_has_given_its_own_waits_for_it`

### SW-07

A slice is shown by one convention however its file stores it, the same as the plane views': from above or from the front the patient's left is on the right of the screen while Radiological is on and on the left otherwise, with the front of the head at the top from above and the head at the top from the front; from the side the front of the head is on the left and the head at the top.

- `crates/volsa-app/src/ui/overlay/upright_tests.rs::a_slice_from_above_has_the_patients_left_on_the_right_however_its_file_stores_it`
- `crates/volsa-app/src/ui/overlay/upright_tests.rs::a_slice_from_the_front_or_the_side_is_the_way_round_the_plane_views_have_it`
- `crates/volsa-app/src/ui/overlay/upright_tests.rs::the_persons_own_flips_and_turns_do_to_every_slice_what_they_do_to_one_stored_upright`

## PL: plugins (design: 2026-10-31-volsa-plugins-design.md)

### PL-01

Adding a plugin copies only the files its description lists, only after every check passes, into a folder named by the description's sum, and checks the copy again; a folder that fails a check is not copied and the first failure is said in a sentence.

- `crates/volsa-app/src/plugins/store_tests.rs::adding_copies_only_the_listed_files_into_a_folder_named_by_the_sum`
- `crates/volsa-app/src/plugins/store_tests.rs::a_failed_copy_leaves_no_folder_behind`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::adding_measures_and_reports_where_it_runs`
- `crates/volsa-plugins/src/folder/tests.rs::a_description_that_breaks_a_rule_says_which`
- `crates/volsa-plugins/src/folder/tests.rs::no_error_sentence_names_a_file`
- `crates/volsa-plugins/src/run/tests.rs::a_plugin_whose_folder_name_is_not_its_sum_is_not_installed`

### PL-02

Every listed file is checked for a plain name, being a regular file, its size and its SHA-256 when added; the network file again by the helper before every run.

- `crates/volsa-plugins/src/folder/tests.rs::a_name_with_a_separator_or_dots_is_refused`
- `crates/volsa-plugins/src/folder/tests.rs::two_names_differing_only_in_case_are_refused`
- `crates/volsa-plugins/src/folder/tests.rs::a_missing_file_is_missing`
- `crates/volsa-plugins/src/folder/tests.rs::a_file_one_byte_short_is_the_wrong_size`
- `crates/volsa-plugins/src/folder/tests.rs::a_file_with_one_byte_changed_has_the_wrong_sum`
- `crates/volsa-plugins/src/folder/tests.rs::a_folder_where_a_file_should_be_is_not_a_file`
- `crates/volsa-plugins/src/folder/tests.rs::a_link_is_refused`
- `crates/volsa-plugins/src/folder/tests.rs::files_over_the_limits_are_refused`
- `crates/volsa-plugins/src/helper/tests.rs::a_changed_network_file_is_refused_before_it_is_opened`

### PL-03

A network that names a non-standard operator domain anywhere (subgraphs included), holds local functions, keeps data outside the listed files, or passes the reader's limits is refused.

- `crates/volsa-plugins/src/folder/tests.rs::a_network_with_an_operator_outside_standard_onnx_is_refused`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::subgraphs_sixteen_deep_are_read_and_seventeen_are_refused`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::a_length_past_the_end_is_not_a_network`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::more_nodes_than_the_reader_counts_are_refused`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::a_file_cut_short_anywhere_is_refused_without_a_panic`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::random_bytes_never_panic`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::a_tensor_kept_elsewhere_is_checked_however_its_location_is_written`
- `crates/volsa-plugins/src/onnx/limit_tests.rs::more_ports_dimensions_or_operator_sets_than_the_reader_keeps_are_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::a_node_in_a_custom_domain_is_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::a_custom_node_inside_an_if_branch_is_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::a_com_microsoft_or_ml_opset_is_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::local_functions_are_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::an_opset_or_ir_version_newer_than_supported_is_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::external_data_named_with_dots_or_unlisted_or_past_the_end_is_refused`
- `crates/volsa-plugins/src/onnx/tests.rs::a_tensor_attribute_with_external_data_is_checked_too`

### PL-04

A description missing any setting that changes the answer, or holding an unknown value, is refused with the field named.

- `crates/volsa-plugins/src/describe/refusal_tests.rs::text_that_is_not_json_is_not_a_description`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::format_two_is_refused_whatever_else_it_holds`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_description_without_a_scaling_names_input_scaling`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::an_unknown_field_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::an_unknown_kind_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_name_with_a_right_to_left_mark_or_a_line_break_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::text_longer_than_its_limit_or_empty_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::an_id_must_be_lower_case_letters_digits_dots_and_dashes`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_sum_that_is_not_sixty_four_hex_digits_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::axes_must_name_each_pair_once`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_spacing_or_a_side_that_is_not_above_nought_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_step_longer_than_its_block_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_fit_needs_exactly_one_of_whole_and_blocks`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::grid_statistics_need_a_whole_box_and_the_lowest_outside`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::percentiles_out_of_order_are_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::dividing_by_nought_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_channel_label_without_a_name_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::names_sharing_an_id_or_a_name_and_side_are_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_contrast_volsa_does_not_know_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_modality_list_must_not_be_empty`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_kind_needs_its_own_output`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::see_through_is_false_when_left_out_true_when_said_and_must_be_true_or_false`

### PL-05

The confirmation card shows "Added by you, not part of Volsa.

- `crates/volsa-app/src/plugins/tests.rs::settings_lines_say_the_examples_words`
- `crates/volsa-app/src/reducer/plugins_tests.rs::an_offered_folder_shows_its_card_and_add_sends_it_on`
- `crates/volsa-app/src/ui/plugins/tests.rs::the_card_says_volsas_words_before_the_plugins`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::offering_a_good_folder_reports_its_card`

### PL-06

A plugin's memory is measured when it is added and on any new device or runtime; a run starts only where the measured need fits; the helper's ordinary memory is capped by the system at that need.

- `crates/volsa-app/src/worker/plugins_run_tests.rs::adding_measures_and_reports_where_it_runs`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_plugin_whose_processor_measurement_fails_is_not_kept`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_run_falls_to_the_processor_when_the_card_has_no_room`
- `crates/volsa-models/tests/helper.rs::a_helper_past_its_cap_is_refused`
- `crates/volsa-plugins/src/measure/tests.rs::measured_figures_round_trip`
- `crates/volsa-plugins/src/measure/tests.rs::a_card_fits_only_with_a_quarter_to_spare_within_its_budget_and_what_is_free`
- `crates/volsa-plugins/src/measure/tests.rs::the_processor_fits_when_the_system_can_promise_the_cap_and_volsas_own_part`
- `crates/volsa-plugins/src/measure/tests.rs::automatic_tries_discrete_cards_then_the_processor`
- `crates/volsa-plugins/src/measure/tests.rs::a_card_not_measured_is_offered_to_be_measured_first`
- `crates/volsa-plugins/src/measure/tests.rs::volsas_own_part_is_a_block_the_labels_and_the_statistics`
- `crates/volsa-plugins/src/measure/tests.rs::measuring_runs_one_made_up_block_and_reports_the_jobs_peak`
- `crates/volsa-plugins/src/measure/tests.rs::measuring_ends_at_once_when_stopped`
- `crates/volsa-plugins/src/run/tests.rs::a_place_not_measured_is_not_run`
- `crates/volsa-plugins/tests/with_runtime.rs::a_cap_below_the_networks_need_is_refused_not_obeyed` (ignored: the gate does not run it)

### PL-07

Plugin networks run only in the helper; when it fails, is stopped or ends early, Volsa keeps running and says why.

- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_helper_that_ends_early_says_so_and_volsa_goes_on`
- `crates/volsa-models/tests/helper.rs::stop_ends_a_helper_at_once`
- `crates/volsa-models/tests/helper.rs::dropping_the_helper_ends_its_process`
- `crates/volsa-plugins/src/helper/tests.rs::a_helper_that_ends_mid_block_is_a_failure_not_a_hang`
- `crates/volsa-plugins/src/helper/tests.rs::every_sentence_is_one_to_show`
- `crates/volsa-plugins/src/run/tests.rs::stop_ends_the_run_as_stopped`

### PL-08

A scan of a modality the plugin does not list, or with none, is refused before anything runs.

- `crates/volsa-app/src/reducer/plugins_tests.rs::a_ct_scan_posts_the_refusal_and_runs_nothing`
- `crates/volsa-plugins/src/accepts/tests.rs::a_ct_scan_is_refused_by_an_mr_plugin_in_words`
- `crates/volsa-plugins/src/accepts/tests.rs::a_scan_with_no_modality_is_refused`

### PL-09

When the scan's description names a contrast other than the plugin's, Volsa warns in plain words and runs only on confirmation; the mismatch is stamped on the result.

- `crates/volsa-app/src/reducer/plugins_tests.rs::a_mismatch_warns_and_runs_only_on_confirmation_with_the_stamp`
- `crates/volsa-app/src/reducer/plugins_tests.rs::cancel_drops_the_warning_and_runs_nothing`
- `crates/volsa-app/src/ui/plugins/tests.rs::the_warning_runs_only_on_run_anyway`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_run_reports_labels_made_by_the_plugin_with_added_by_you_and_the_stamp`
- `crates/volsa-plugins/src/accepts/tests.rs::a_t2_scan_warns_a_t1_plugin_with_the_exact_words`
- `crates/volsa-plugins/src/accepts/tests.rs::diffusion_warns_a_t1_plugin`

### PL-10

When the scan's description names no contrast, the result is stamped "Contrast not confirmed".

- `crates/volsa-plugins/src/accepts/tests.rs::t1_and_t2_together_are_not_said`
- `crates/volsa-plugins/src/accepts/tests.rs::no_contrast_word_is_not_said`

### PL-11

The banner and the stamps are on the result in the Labels tab, the plane and 3D captions, the kept files, a saved table and the exported CSV.

- `crates/volsa-app/src/parts_table.rs::the_csv_starts_with_the_banner_and_the_stamp`
- `crates/volsa-app/src/ui/parts/labelling/made_tests.rs::labels_a_plugin_made_say_it_was_added_by_the_person_then_where_and_when_it_ran`
- `crates/volsa-app/src/ui/planes/layer_tests.rs::the_planes_say_labels_a_plugin_made_were_added_by_you`
- `crates/volsa-app/src/ui/scene/captions/tests.rs::the_scene_says_solids_a_plugin_made_were_added_by_you`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_run_reports_labels_made_by_the_plugin_with_added_by_you_and_the_stamp`
- `crates/volsa-labels/src/made/added_tests.rs::added_by_you_round_trips_through_a_written_table`
- `crates/volsa-labels/src/made/added_tests.rs::the_banner_is_word_for_word`

### PL-12

The grid follows `spacing_mm`, `axes` and `layout`; a whole grid is centred and its cut said; blocks cover every voxel; mapping back puts each label where its voxel lies, for every axis code.

- `crates/volsa-plugins/src/blocks/tests.rs::blocks_cover_the_grid_and_the_last_lies_against_the_end`
- `crates/volsa-plugins/src/blocks/tests.rs::every_voxel_is_owned_by_exactly_one_block`
- `crates/volsa-plugins/src/fit/tests.rs::a_channels_last_network_is_read_so`
- `crates/volsa-plugins/src/grid/bead_tests.rs::every_axis_code_puts_the_bead_back_where_it_was`
- `crates/volsa-plugins/src/grid/bead_tests.rs::a_scan_stored_another_way_round_keeps_the_bead`
- `crates/volsa-plugins/src/grid/bead_tests.rs::a_tilted_scan_keeps_the_bead`
- `crates/volsa-plugins/src/grid/tests.rs::a_one_mm_scan_at_one_mm_samples_its_own_values`
- `crates/volsa-plugins/src/grid/tests.rs::halving_the_spacing_doubles_the_sides_and_interpolates`
- `crates/volsa-plugins/src/grid/tests.rs::a_grid_turned_round_reads_from_the_far_end`
- `crates/volsa-plugins/src/grid/tests.rs::a_box_larger_than_the_grid_is_surrounded_with_outside`
- `crates/volsa-plugins/src/grid/tests.rs::a_box_smaller_along_one_axis_and_larger_along_another_cuts_and_surrounds`
- `crates/volsa-plugins/src/grid/tests.rs::sampling_a_region_asks_only_for_its_own_voxels`
- `crates/volsa-plugins/src/grid/tests.rs::a_scan_of_thick_slices_has_fewer_voxels_at_one_mm_than_stored`
- `crates/volsa-plugins/src/run/tests.rs::a_whole_box_run_gives_labels_and_the_box_note_when_the_scan_reaches_past_it`
- `crates/volsa-segment/src/prepare/towards_tests.rs::a_turn_towards_ras_is_synthsegs_turn`
- `crates/volsa-segment/src/prepare/towards_tests.rs::a_volume_as_stored_turns_to_lia_by_its_letters`
- `crates/volsa-segment/src/prepare/towards_tests.rs::each_axis_steps_towards_its_letter`

### PL-13

Each scaling gives the figures section 8.3 defines.

- `crates/volsa-plugins/src/scaling/tests.rs::percentiles_of_a_ramp_are_within_a_bin_of_numpys`
- `crates/volsa-plugins/src/scaling/tests.rs::percentiles_scale_and_hold_between_nought_and_one`
- `crates/volsa-plugins/src/scaling/tests.rs::z_score_above_zero_ignores_the_air`
- `crates/volsa-plugins/src/scaling/tests.rs::fixed_clips_then_subtracts_and_divides`
- `crates/volsa-plugins/src/scaling/tests.rs::none_leaves_values_as_stored`
- `crates/volsa-plugins/src/scaling/tests.rs::over_the_grid_counts_the_surroundings_at_the_lowest_value`
- `crates/volsa-plugins/src/scaling/tests.rs::a_flat_scan_is_refused_in_words`
- `crates/volsa-plugins/src/scaling/tests.rs::zero_outside_becomes_zero_after_scaling`
- `crates/volsa-plugins/src/scaling/tests.rs::gathering_a_long_scan_holds_one_slab`
- `crates/volsa-plugins/src/scaling/tests.rs::percentiles_are_numpys_exactly_when_each_value_has_its_own_bin`
- `crates/volsa-plugins/src/scaling/tests.rs::above_zero_the_surroundings_are_the_scans_lowest_and_are_not_counted`

### PL-14

Scores, chances and labels are finished as section 9.1 says; a label not named, a number not finite, or an answer of the wrong size stops the run with a sentence.

- `crates/volsa-plugins/src/finish/tests.rs::scores_take_the_largest_and_the_first_on_ties`
- `crates/volsa-plugins/src/finish/tests.rs::channels_last_scores_are_read_so`
- `crates/volsa-plugins/src/finish/tests.rs::a_chance_above_the_threshold_is_the_label`
- `crates/volsa-plugins/src/finish/tests.rs::sixty_four_bit_labels_are_taken_and_an_unnamed_one_is_refused`
- `crates/volsa-plugins/src/finish/tests.rs::a_nan_or_a_wrong_shape_or_kind_stops_with_a_sentence`
- `crates/volsa-plugins/src/helper/tests.rs::an_answer_that_is_not_finite_comes_back_with_its_sentence`
- `crates/volsa-plugins/src/label_map/tests.rs::the_largest_piece_is_kept_when_asked_and_the_names_make_the_table`
- `crates/volsa-plugins/src/label_map/tests.rs::nothing_labelled_says_so`

### PL-15

In blocks, each voxel takes its label from the nearest block's centre, and Volsa's memory does not grow with the number of parts.

- `crates/volsa-plugins/src/blocks/tests.rs::ties_go_to_the_earlier_block`
- `crates/volsa-plugins/src/blocks/tests.rs::a_voxel_is_owned_by_the_block_whose_centre_is_nearest`
- `crates/volsa-plugins/src/label_map/tests.rs::blocks_put_together_give_each_voxel_its_owners_label`
- `crates/volsa-plugins/src/measure/tests.rs::volsas_own_part_is_a_block_the_labels_and_the_statistics`
- `crates/volsa-plugins/src/run/tests.rs::a_block_run_gives_the_same_labels_and_the_blocks_note`
- `crates/volsa-plugins/src/scaling/tests.rs::gathering_a_long_scan_holds_one_slab`
- `crates/volsa-plugins/tests/with_runtime.rs::the_same_network_in_blocks_gives_the_same_labels` (ignored: the gate does not run it)

### PL-16

SynthSeg's labels are unchanged: its golden tests pass unchanged.

- `crates/volsa-segment/src/prepare/towards_tests.rs::a_turn_towards_ras_is_synthsegs_turn`

### PL-17

Remove deletes Volsa's copy and keeps the results, which still name the plugin and version.

- `crates/volsa-app/src/plugins/store_tests.rs::removing_deletes_the_copy`
- `crates/volsa-app/src/reducer/plugins_tests.rs::remove_asks_before_it_removes`
- `crates/volsa-app/src/ui/plugins/tests.rs::removing_a_plugin_asks_first`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_result_is_found_by_the_plugins_identity_after_a_new_version_and_after_removing_it`
- `crates/volsa-labels/src/made/added_tests.rs::added_by_you_round_trips_through_a_written_table`

### PL-18

A plugin with the same id and another version replaces the old only after the person confirms, naming both versions.

- `crates/volsa-app/src/plugins/store_tests.rs::a_plugin_with_the_same_id_is_found_for_replacing`
- `crates/volsa-app/src/plugins/tests.rs::a_card_names_the_version_it_replaces`
- `crates/volsa-app/src/ui/plugins/tests.rs::the_card_says_volsas_words_before_the_plugins`

### PL-19

Volsa never downloads a plugin, and shows a plugin's source only as text.

- `crates/volsa-app/src/ui/plugins/tests.rs::a_source_is_text_not_a_link`

### PL-20

A description's words are shown only inside the "Added by you" frame, printable, cut to their lengths.

- `crates/volsa-app/src/ui/plugins/tests.rs::each_entry_says_what_it_is_and_its_buttons_ask_for_their_actions`
- `crates/volsa-labels/src/made/added_tests.rs::a_damaged_added_by_you_never_makes_a_table_unreadable`
- `crates/volsa-labels/src/made/added_tests.rs::text_too_long_is_cut_as_a_reader_cuts_it`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::a_name_with_a_right_to_left_mark_or_a_line_break_is_refused`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::text_longer_than_its_limit_or_empty_is_refused`

### PL-21

No scan value is written to disk to run a plugin.

- `crates/volsa-plugins/src/helper/frame_tests.rs::a_frame_round_trips`
- `crates/volsa-plugins/src/helper/frame_tests.rs::a_length_over_one_gibibyte_is_refused_before_anything_is_read`
- `crates/volsa-plugins/src/helper/frame_tests.rs::a_frame_cut_short_is_an_error_not_a_panic`
- `crates/volsa-plugins/src/helper/tests.rs::a_job_is_opened_and_each_block_answered_with_labels`

### PL-22

Each plugin is an action "Run *name*" in the list of actions, found by search.

Not shown by a test, recorded check or measurement: its Notes say whether it is shown another way, such as by reading, or is not yet met.

### PL-23

A plugin run and a labelling run never run at once; a new one stops the old.

- `crates/volsa-app/src/reducer/plugins_tests.rs::a_plugin_run_stops_a_labelling_run_and_the_other_way`

### PL-24

The plugin screens work pressed in order in the window as it now is: "Add a plugin…" in the Tools tab asks for a folder and adds nothing; the card's Add adds the plugin and it is listed once measured; Run runs it on the scan in the scene, after Run anyway where it warns, and the labels say which plugin made them; Remove asks first and its Remove takes the plugin off the list.

- `crates/volsa-app/src/ui/plugins/pressed_tests.rs::a_plugin_is_added_run_and_removed_by_pressing_the_buttons_in_order`
- `crates/volsa-app/src/worker/plugins_run_tests.rs::a_real_plugin_is_added_and_run_through_volsa_itself` (ignored: the gate does not run it)

### PL-25

While labels a plugin made are open on this series, its entry in the Tools tab shows a switch, "Show on the scan", that shows or hides all of their parts at once, and a "Strength" slider, from a tenth to whole, greyed while they are hidden, that sets how solid all of them are.

- `crates/volsa-app/src/reducer/plugin_shown_tests.rs::a_plugins_labels_are_drawn_through_the_rest_only_when_its_description_asks`
- `crates/volsa-app/src/reducer/plugin_shown_tests.rs::the_plugins_switch_and_slider_work_on_every_part_it_made`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::a_plugins_entry_shows_and_hides_every_part_it_made_while_they_are_open`
- `crates/volsa-plugins/src/describe/refusal_tests.rs::see_through_is_false_when_left_out_true_when_said_and_must_be_true_or_false`
- `crates/volsa-render/src/offscreen_scene/through_tests.rs::several_parts_can_be_drawn_through_the_rest_at_once`

## EX: saying what kind of scan it is (12 November 2026)

### EX-01

The kind of a scan is told only from the scanner's own words that are in the vocabulary of the plain names, and from the modality its files state; never from a timing.

- `crates/volsa-app/src/naming/explain/tests.rs::every_weighting_and_modality_of_the_vocabulary_has_its_sentences`
- `crates/volsa-app/src/naming/explain/tests.rs::a_kind_the_scanner_wrote_is_explained_with_the_words_it_was_read_from`
- `crates/volsa-app/src/naming/explain/tests.rs::nothing_is_said_of_brightness_for_a_kind_that_is_unknown_or_mixed`
- `crates/volsa-app/src/naming/explain/tests.rs::other_modalities_are_told_by_what_the_files_name_them`

### EX-02

A way of making the picture is told before the contrast written with it (T2 FLAIR is a FLAIR, T1 FLAIR is its own kind, diffusion with ADC is the ADC map); kinds that do not go together are told as no kind.

- `crates/volsa-app/src/naming/explain/tests.rs::a_way_of_making_the_picture_is_told_before_its_contrast`
- `crates/volsa-app/src/naming/explain/tests.rs::nothing_is_said_of_brightness_for_a_kind_that_is_unknown_or_mixed`

### EX-03

What is bright and dark is not said where the files say something that could change it: a description that also writes a word for fat suppression, a dye, an inversion or a worked-out picture; a series of several volumes; a picture in colour.

- `crates/volsa-app/src/naming/explain/tests.rs::a_word_that_changes_the_contrast_stops_what_is_bright_being_said`
- `crates/volsa-app/src/naming/explain/tests.rs::several_volumes_and_colour_stop_what_is_bright_being_said`

### EX-04

How fine a scan is comes only from distances its files gave: the slices and their plane, the distance between them, the size of a pixel, and that from the other two sides it is no sharper than the distance between slices.

- `crates/volsa-app/src/naming/explain/tests.rs::how_fine_the_scan_is_comes_only_from_distances_the_files_gave`

### EX-05

Every sentence describes a kind of scan and none the person's own: each ends with "This describes the kind of scan, not what yours shows.", none holds a word that suggests a finding, and a file that is no scan of the body is told only that.

- `crates/volsa-app/src/naming/explain/tests.rs::a_file_that_is_no_scan_of_the_body_is_told_only_that`
- `crates/volsa-app/src/ui/tabs/view/about_tests.rs::the_kind_of_the_scan_in_the_active_viewport_is_told_last_in_the_tab`

### EX-06

The scanner's description is made printable before it is repeated, the sentences wrap within the narrowest panel, and nothing is drawn with no scan shown.

- `crates/volsa-app/src/naming/explain/tests.rs::a_description_is_made_printable_before_it_is_repeated`
- `crates/volsa-app/src/ui/tabs/view/about_tests.rs::nothing_is_told_with_no_scan_shown`
- `crates/volsa-app/src/ui/tabs/view/about_tests.rs::the_sentences_wrap_within_the_narrowest_panel`

## LO: opening where you left off (12 November 2026)

### LO-01

A series opened again is put back as it was left: on the slice shown, in the window if the person had set one themselves, in the colours it was left in (CM-10), and zoomed, moved, flipped and turned as it was.

- `crates/volsa-app/src/places/tests.rs::a_place_gives_back_the_viewport_it_was_taken_from`
- `crates/volsa-app/src/places/tests.rs::a_window_volsa_chose_is_not_part_of_a_place`
- `crates/volsa-app/src/places/tests.rs::a_series_just_chosen_is_on_its_middle_slice_fitted_in_volsas_own_window`
- `crates/volsa-app/src/reducer/places_tests.rs::a_kept_place_is_put_back_on_a_series_still_as_choosing_it_left_it`
- `crates/volsa-app/src/reducer/places_tests.rs::a_window_that_was_volsas_own_choice_is_not_kept_and_is_chosen_again`
- `crates/volsa-app/src/reducer/places_tests.rs::a_series_that_leaves_its_viewport_has_its_place_written_and_comes_back_to_it`
- `crates/volsa-app/src/reducer/places_tests.rs::a_linked_viewport_put_back_takes_the_planes_position_with_it`
- `crates/volsa-app/src/reducer/places_tests.rs::stepping_to_another_volume_keeps_the_slice_and_the_view_it_was_stepped_from`
- `crates/volsa-app/src/session/places_tests.rs::a_study_opened_again_comes_back_to_the_series_slice_window_and_view_it_was_left_at`
- `crates/volsa-app/src/session/places_tests.rs::opening_another_export_keeps_where_the_series_of_the_first_were_left`

### LO-02

A study opened again opens on the series last shown in its first viewport, in place of the series Volsa would choose itself, when that series is still in the export.

- `crates/volsa-app/src/places/kept/tests.rs::of_several_studies_the_first_series_of_the_one_written_last_is_given`
- `crates/volsa-app/src/reducer/places_tests.rs::the_series_kept_as_the_studys_first_is_opened_in_place_of_volsas_own_choice`
- `crates/volsa-app/src/reducer/places_tests.rs::a_series_the_person_chose_is_still_what_is_shown_and_becomes_the_studys_first`
- `crates/volsa-app/src/reducer/places_tests.rs::a_first_series_that_is_no_longer_in_the_export_is_not_looked_for`
- `crates/volsa-app/src/session/places_tests.rs::a_study_opened_again_comes_back_to_the_series_slice_window_and_view_it_was_left_at`
- `crates/volsa-app/src/session/places_tests.rs::a_series_opened_by_the_person_is_shown_whatever_series_was_kept_as_the_first`

### LO-03

A kept place never takes the place of what the person has done: it is put back only on a viewport that still shows its series and is still as choosing the series left it (the middle slice, fitted, Volsa's own window, not playing).

- `crates/volsa-app/src/reducer/places_tests.rs::a_kept_place_does_not_take_the_place_of_what_the_person_has_done`
- `crates/volsa-app/src/reducer/places_tests.rs::a_series_the_person_chose_is_still_what_is_shown_and_becomes_the_studys_first`

### LO-04

Nothing is written where the places are kept until what is kept for the open export has been read, so that Volsa's own starting place is never written over the one the person left; what was read for an export no longer open is ignored.

- `crates/volsa-app/src/reducer/places_tests.rs::nothing_is_written_before_what_is_kept_has_been_read`
- `crates/volsa-app/src/session/places_tests.rs::closing_before_what_is_kept_has_been_read_leaves_the_file_as_it_was`
- `crates/volsa-app/src/worker/newest.rs::of_two_writes_of_one_series_the_later_is_the_one_left`
- `crates/volsa-app/src/worker/newest.rs::a_later_write_of_another_series_does_not_leave_this_ones_out`

### LO-05

The file holds a hash for each series and each study (the hash the saved views are filed under), numbers, and a running count of what was written: no identifier, no description, no name, no path and no date or time.

- `crates/volsa-app/src/places/kept/tests.rs::the_file_holds_keys_and_numbers_and_nothing_else`
- `crates/volsa-app/src/session/places_tests.rs::a_study_opened_again_comes_back_to_the_series_slice_window_and_view_it_was_left_at`
- `crates/volsa-app/src/views.rs::the_key_of_a_series_is_a_hash_that_does_not_give_the_identifier_away`

### LO-06

The file holds places for at most 500 series and first series for at most 500 studies; past that the ones written longest ago are dropped, told by the running count and not by a time.

- `crates/volsa-app/src/places/kept/tests.rs::past_the_most_that_are_kept_the_ones_written_longest_ago_are_dropped`
- `crates/volsa-app/src/places/kept/tests.rs::a_file_with_far_too_many_entries_is_cut_to_the_most_in_one_write`

### LO-07

The file is read and written by the one rule every kept file follows (KF-05): missing, it holds nothing; one that cannot be read holds nothing, is left alone, and is put aside with `.unread` after its name before another is written; the places of other series are left as they are.

- `crates/volsa-app/src/kept_file.rs::each_of_the_five_kept_files_puts_one_it_cannot_read_aside_before_writing_another`
- `crates/volsa-app/src/places/kept/tests.rs::places_that_are_saved_are_loaded_again_and_those_of_other_series_are_left`
- `crates/volsa-app/src/places/kept/tests.rs::a_file_that_cannot_be_read_holds_nothing_and_is_put_aside_not_written_over`
- `crates/volsa-app/src/session/places_tests.rs::a_damaged_file_of_places_is_put_aside_whole_before_another_is_written`

### LO-08

Numbers read from the file are trusted no further than a place can be: a slice past the last becomes the last; a number that is not a number, a zoom Volsa does not go to, a picture moved out of all reach or more than three quarter turns makes the place one that is ignored; a window is held as any window is.

- `crates/volsa-app/src/places/kept/tests.rs::a_number_too_large_to_be_one_is_read_and_then_refused_as_a_place`
- `crates/volsa-app/src/places/kept/tests.rs::a_number_past_what_can_be_read_drops_its_entry_alone`
- `crates/volsa-app/src/places/tests.rs::a_place_never_holds_what_is_not_a_number`
- `crates/volsa-app/src/places/tests.rs::a_slice_past_the_end_becomes_the_last_and_a_series_of_no_slices_has_no_place`
- `crates/volsa-app/src/places/tests.rs::numbers_that_are_not_numbers_or_out_of_all_reach_are_refused`
- `crates/volsa-app/src/places/tests.rs::a_window_too_narrow_to_show_anything_is_widened_as_any_window_is`
- `crates/volsa-app/src/reducer/places_tests.rs::numbers_that_cannot_be_a_place_are_refused_and_a_slice_past_the_end_is_the_last`

### LO-09

A place is written when its series leaves its viewport, when another export is opened, when the window closes (before it has closed), and at a slow pace while the window is in use; not at every slice scrolled to.

- `crates/volsa-app/src/reducer/places_tests.rs::an_export_read_through_asks_for_what_is_kept_for_its_series_and_studies`
- `crates/volsa-app/src/reducer/places_tests.rs::a_series_that_leaves_its_viewport_has_its_place_written_and_comes_back_to_it`
- `crates/volsa-app/src/reducer/places_tests.rs::opening_another_export_writes_where_every_series_shown_was_left`
- `crates/volsa-app/src/reducer/places_tests.rs::keeping_writes_what_has_changed_once_and_nothing_when_nothing_has`
- `crates/volsa-app/src/session/places_tests.rs::a_study_opened_again_comes_back_to_the_series_slice_window_and_view_it_was_left_at`
- `crates/volsa-app/src/ui/remembered.rs::places_are_kept_at_a_slow_pace_and_not_at_once`

## SL: sliders (13 November 2026)

### SL-01

The View tab has Brightness and Contrast sliders beside the W and L numbers, moving the same window: sliding right is brighter and sharper.

- `crates/volsa-app/src/ui/tabs/view/sliders.rs::the_sliders_reach_half_as_far_again_as_the_slice_spans_on_either_side`
- `crates/volsa-app/src/ui/tabs/view/sliders.rs::a_window_typed_beyond_the_reach_is_held_whole`
- `crates/volsa-app/src/ui/tabs/view/sliders.rs::a_window_of_no_width_still_gives_the_sliders_room`

### SL-02

The View tab has a Slice slider (for a series of two slices or more) and a Speed slider for playback, each named for a screen reader and fitting the narrowest panel.

- `crates/volsa-app/src/ui/access_tests.rs::every_interactive_node_has_a_name`
- `crates/volsa-app/src/ui/tabs/view/about_tests.rs::the_sentences_wrap_within_the_narrowest_panel`

### SL-03

A series' card in the rail can be dragged and let go over any slice viewport, which then shows it; while it is carried its name follows the pointer and the viewport under it is outlined.

- `crates/volsa-app/src/ui/rail/card_tests.rs::a_card_pressed_and_moved_carries_its_series_to_be_let_go_over_a_viewport`
- `crates/volsa-app/src/ui/viewport/dropped_tests.rs::a_series_let_go_over_a_viewport_is_shown_in_it`
- `crates/volsa-app/src/ui/viewport/dropped_tests.rs::a_series_let_go_elsewhere_changes_nothing`

## VN: highlighting veins (13 November 2026)

### VN-01

The Tools tab has "Highlight veins" under "Part of Volsa", after labelling, with a line under its button that says it highlights thin dark tubes, mostly veins on an SWI or T2* scan, that it is a filter and not a trained model, that some are not veins and not every vein is found, and that it shows on top of any labels open; search finds it.

- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::highlight_veins_comes_after_labelling_and_its_button_highlights_them`

### VN-02

It runs only on a series whose volume is built and while no labels are being read or made; otherwise the line under the button says why.

- `crates/volsa-app/src/reducer/labels_open_tests.rs::highlighting_veins_starts_once_there_is_a_volume_and_not_twice_at_once`
- `crates/volsa-segment/src/veins/tests.rs::the_table_names_one_approximate_part`

### VN-03

The filter keeps thin dark tubes inside the head and not dark sheets, dark balls or the air round the head; a scan of one slice, one with nothing bright, and one with no tube are refused in a sentence; it stops when asked.

- `crates/volsa-app/src/worker/labelling_taken_tests.rs::highlighting_veins_on_a_scan_with_no_tube_says_none_were_found`
- `crates/volsa-segment/src/veins/tests.rs::finds_the_tube_and_not_the_sheet_the_ball_or_the_air`
- `crates/volsa-segment/src/veins/tests.rs::a_scan_of_one_slice_or_nothing_bright_is_refused`
- `crates/volsa-segment/src/veins/tests.rs::stopping_ends_the_work`
- `crates/volsa-segment/src/veins/tests.rs::eigenvalues_of_known_matrices`
- `crates/volsa-segment/src/veins/tests.rs::only_a_dark_tube_scores`
- `crates/volsa-segment/src/veins/tests.rs::small_pieces_go_and_large_ones_stay`
- `crates/volsa-segment/src/veins/tests.rs::a_scan_with_no_tube_says_none_were_found`

### VN-04

The result says who made it ("Dark-tube filter (no trained model)", on the processor, the day) and, when the series is not named as SWI or T2* in the series list, that what is highlighted may not be veins at all.

Not shown by a test, recorded check or measurement: its Notes say whether it is shown another way, such as by reading, or is not yet met.

### VN-05

With labels open on the study, the tubes found are put onto them as one more part on their grid (a voxel of theirs is in a tube when any of 27 points spread through it falls in one), drawn over any part it had, and every part is counted again; the labels say in their notes that the part was added by a filter.

- `crates/volsa-app/src/reducer/labels_open_tests.rs::veins_are_put_onto_labels_open_on_the_study_and_open_alone_otherwise`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::once_found_the_veins_are_a_switch_that_shows_and_hides_them`
- `crates/volsa-segment/src/veins/tests.rs::tubes_are_put_onto_the_labels_open_as_one_more_part_and_counted`
- `crates/volsa-segment/src/veins/tests.rs::tubes_outside_the_labels_box_are_none_found`

### VN-06

In the 3D view the veins are drawn through the other parts, as if they were glass: as strong as their strength where nothing is in front of them, and fainter where other parts are.

- `crates/volsa-app/src/reducer/labels_open_tests.rs::the_veins_found_are_drawn_through_the_other_parts_in_3d_and_no_other_part_is`
- `crates/volsa-app/src/reducer/labels_open_tests.rs::labels_start_a_little_see_through_and_the_veins_found_fainter_still`
- `crates/volsa-render/src/offscreen_scene/through_tests.rs::a_part_drawn_through_the_rest_is_seen_behind_them_fainter_than_in_front`
- `crates/volsa-render/src/offscreen_scene/through_tests.rs::a_fainter_part_drawn_through_shows_less_strongly`

### VN-07

Labels open on a study, the veins found among them, are drawn over the slices of the Slices layout as over the planes, by the slice shader from the labels the graphics device already holds (nothing is copied or drawn on the processor): a line a screen pixel wide round each part, the inside tinted when they are filled, nothing when they are off, white round the part selected; only on series of the study they were opened on.

- `crates/volsa-render/src/offscreen/tests.rs::labels_open_are_outlined_on_a_slice_with_the_inside_left_as_it_is`
- `crates/volsa-render/src/offscreen/tests.rs::labels_filled_tint_the_inside_of_the_part_on_a_slice`
- `crates/volsa-render/src/offscreen/tests.rs::labels_turned_off_leave_a_slice_untouched`

### VN-08

When labels are taken in, whether veins found, a brain labelled, a plugin's result or a label file read, the 3D view turns to its solids look (Parts), so that they are seen at once and not hidden inside the surface of the head; the camera is fitted to them as when the look is chosen.

- `crates/volsa-app/src/reducer/labels_tests.rs::labels_taken_in_turn_the_3d_view_to_its_solids_so_they_are_seen`

### QS-01

While the scene shows a series whose description names it as phase ("PHA" or "phase", in any case, as GE's "FILT_PHA: 3D Ax eSWAN"), the Tools tab has "Susceptibility map" after "Highlight veins", with a button "Make a susceptibility map" and a line under it that says it works out an approximate map of how strongly tissue is drawn into the magnet's field, that veins and iron-rich areas show bright, that filtered phase gives smaller numbers than true, and that it is not a measurement; any other series is offered none; search finds it.

- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::a_phase_series_is_offered_a_susceptibility_map_whose_button_makes_it`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::a_series_that_is_not_phase_is_offered_no_map`

### QS-02

The map is asked for only of a phase series whose volume is built, whose files give its echo time and field strength, while no map is being made or shown; otherwise nothing is asked and the line under the button, and a notice, say why.

- `crates/volsa-app/src/reducer/susceptibility/tests.rs::the_button_asks_for_a_map_only_of_a_phase_series_with_its_volume_built`
- `crates/volsa-app/src/reducer/susceptibility/tests.rs::a_map_is_not_asked_for_and_the_reason_is_said_when_it_cannot_be_made`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::why_no_map_can_be_made_is_said_under_the_button`

### QS-03

The map is worked out on a worker from the phase volume kept, on the phase's own grid in parts per billion, 0 outside the head found from the phase; phase is read as radians, thousandths of a radian or 12-bit turns; the main field is taken to run head to foot along whichever side of the scan lies so; the map is turned so that its strongest values are positive; what cannot be mapped (too few slices, no echo time or field strength, values that are not phase, no head) is refused in a sentence, and the phase stays shown.

- `crates/volsa-app/src/reducer/susceptibility/tests.rs::a_map_that_could_not_be_made_leaves_the_phase_shown_and_says_why`
- `crates/volsa-app/src/worker/susceptibility/tests.rs::a_map_is_kept_in_place_of_the_phase_and_said_to_be_ready_as_a_volume_is`
- `crates/volsa-app/src/worker/susceptibility/tests.rs::what_is_not_phase_is_refused_in_a_sentence`
- `crates/volsa-app/src/worker/susceptibility/tests.rs::with_no_phase_volume_kept_it_says_so`
- `crates/volsa-segment/src/susceptibility/tests.rs::phase_is_read_as_radians_thousandths_or_twelve_bit_turns`
- `crates/volsa-segment/src/susceptibility/tests.rs::the_main_field_runs_head_to_foot_along_whichever_side_lies_so`
- `crates/volsa-segment/src/susceptibility/tests.rs::a_ball_drawn_into_the_field_is_given_back_whichever_way_the_phase_turns`
- `crates/volsa-segment/src/susceptibility/tests.rs::what_cannot_be_mapped_is_refused_in_a_sentence`

### QS-04

When it is ready the map is shown in place of the phase in the 2D slices, the planes and the 3D view, each of which says "Susceptibility map (approximate), worked out from this phase"; every view showing it is set to the window centred on 0, 300 ppb wide, and not the phase's; values under the pointer are read in ppb.

- `crates/volsa-app/src/reducer/susceptibility/tests.rs::a_map_ready_is_shown_through_its_own_window_in_place_of_the_phase`
- `crates/volsa-app/src/reducer/susceptibility/tests.rs::a_region_is_not_measured_on_a_map`
- `crates/volsa-app/src/volume_store.rs::a_map_is_shown_in_place_of_its_series_but_is_never_taken_for_its_own_values`

### QS-05

While the map is shown its button reads "Back to the phase", which gives the map up and builds the series' own volume again the usual way, the view kept; opening another series, or another export, gives the map up too, and the state no longer says one is shown.

- `crates/volsa-app/src/reducer/susceptibility/tests.rs::opening_another_series_gives_up_the_map_and_the_state_no_longer_claims_one`
- `crates/volsa-app/src/reducer/susceptibility/tests.rs::opening_another_export_leaves_no_map_claimed`
- `crates/volsa-app/src/reducer/susceptibility/tests.rs::back_to_the_phase_asks_for_its_volume_built_the_usual_way_and_keeps_the_view`
- `crates/volsa-app/src/ui/tabs/tools/tests.rs::while_the_map_is_shown_its_button_goes_back_to_the_phase`

## SG: segmentations stored in DICOM (14 November 2026)

### SG-01

A file whose SOP class is Segmentation Storage is listed among the export's documents as "Segmentation", titled by its content label or else its series description, and never as a scan series, though it holds pixels.

- `crates/volsa-dicom/src/segmentation/tests.rs::a_segmentation_is_listed_as_a_document_and_never_as_a_scan`

### SG-02

Opened, the segmentation says it marks parts of a scan and offers "Open as labels".

- `crates/volsa-app/src/reducer/documents_tests.rs::a_segmentation_opens_as_labels_only_onto_a_volume_of_its_study`
- `crates/volsa-app/src/reducer/documents_tests.rs::only_a_segmentation_opens_as_labels`
- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`

### SG-03

BINARY masks (one bit a pixel, frames running on bit after bit, not starting on a whole byte) and FRACTIONAL masks (one byte a pixel, in the segment at half the maximum fractional value or more) are put into one grid, each frame's mask into the slice it lies on with its segment number; where segments overlap the larger number is kept.

- `crates/volsa-dicom/src/segmentation/tests.rs::binary_masks_that_do_not_fill_whole_bytes_land_on_their_voxels`
- `crates/volsa-dicom/src/segmentation/tests.rs::fractional_masks_are_cut_at_half_their_most`

### SG-04

The grid is placed from the frames' orientation, pixel spacing and positions: oblique frames, frames stored out of order, and whole slices with no frame are placed where the file says; frames between steps (unevenly spaced), frames off one grid, and a grid over 256 Mi voxels are refused in a sentence.

- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::an_oblique_grid_puts_each_voxel_centre_where_its_frame_says`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::frames_stored_out_of_order_go_to_their_own_slices`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::whole_slices_with_no_frame_are_kept_empty`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::unevenly_spaced_frames_are_refused_in_a_sentence`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::frames_shifted_within_their_plane_are_refused`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::one_frame_steps_by_the_spacing_the_file_states`
- `crates/volsa-dicom/src/segmentation/geometry_tests.rs::a_grid_too_large_is_refused_before_room_is_made_for_it`

### SG-05

Compressed masks, masks cut short, damaged or truncated files and files that are not segmentations are refused in a sentence with no path, without stopping Volsa.

- `crates/volsa-app/src/worker/segmentation/tests.rs::a_segmentation_that_cannot_be_read_fails_in_a_sentence_with_no_path`
- `crates/volsa-dicom/src/segmentation/tests.rs::compressed_masks_are_refused_in_a_sentence`
- `crates/volsa-dicom/src/segmentation/tests.rs::masks_cut_short_are_refused`
- `crates/volsa-dicom/src/segmentation/tests.rs::damaged_or_truncated_files_are_refused_without_a_panic`
- `crates/volsa-dicom/src/segmentation/tests.rs::a_file_that_is_not_a_segmentation_is_refused`

### SG-06

Read on a worker, each segment that marks a voxel is one part, named by its segment label (or "Segment N") and coloured by its recommended CIELab colour turned into sRGB (or the colour a label of its number has); the labels are drawn like any labels and are not saved as Volsa's own.

- `crates/volsa-app/src/worker/segmentation/tests.rs::a_segmentation_is_read_on_a_worker_as_labels_with_its_names_and_colours`
- `crates/volsa-app/src/worker/segmentation/tests.rs::fractional_masks_are_said_to_be_cut_at_half`
- `crates/volsa-dicom/src/segmentation/tests.rs::segments_keep_their_names_order_and_titles`
- `crates/volsa-dicom/src/segmentation/tests.rs::a_recommended_colour_is_turned_from_cielab_into_srgb`

## UT-A: tidier tabs (15 November 2026)

### UT-A-01

The View, Measure and Labels tabs each have one fold, "More", drawn the same way in each, closed until it is opened; a click on its heading opens or closes it, and each tab's fold stays as it was left.

- `crates/volsa-app/src/ui/tabs/fold.rs::a_fold_is_closed_until_it_is_opened_and_stays_as_it_was_left`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::the_window_numbers_and_the_switches_of_the_planes_are_under_the_view_tabs_more`

### UT-A-02

In the View tab the W and L number boxes, "Smooth the planes" and "Link the views" are under More and not drawn while it is closed.

- `crates/volsa-app/src/ui/access_tests/names.rs::the_fields_of_the_view_tab_say_what_they_set`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::the_window_numbers_and_the_switches_of_the_planes_are_under_the_view_tabs_more`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::what_stays_in_sight_in_the_view_tab_is_drawn_with_more_closed`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`

### UT-A-03

The playback speed has no number box: the Speed slider says its speed, whole or to a half, in slices a second ("Speed 10 /s"), and is called "Playback speed" for a screen reader.

- `crates/volsa-app/src/ui/access_tests/names.rs::the_fields_of_the_view_tab_say_what_they_set`
- `crates/volsa-app/src/ui/tabs/view/sliders.rs::the_speed_is_said_whole_or_to_a_half`

### UT-A-04

In the Measure tab the Angle and Region tools and "Save as JSON…" are under More; Move, Ruler, Marker, Undo, Redo, the list, "Save as CSV…" and "Clear all" stay in sight.

- `crates/volsa-app/src/ui/tabs/fold_tests.rs::the_angle_and_region_tools_and_saving_as_json_are_under_the_measure_tabs_more`
- `crates/volsa-app/src/ui/tabs/measure/tests.rs::clicking_down_the_tab_finds_everything_it_offers`

### UT-A-05

In the Labels tab "Save as…" (labels Volsa made, as a file), "Names…" and the On planes choice (Off, Outline, Filled) are under More; "Save as CSV…", "Show all" and "Close" stay in sight.

- `crates/volsa-app/src/ui/tabs/fold_tests.rs::saving_the_labels_their_names_and_how_they_are_drawn_are_under_the_labels_tabs_more`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::the_overview_of_the_groups_has_no_show_or_hide_of_its_own`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::hiding_a_group_from_its_own_box_in_the_list_sends_group_show`
- `crates/volsa-app/src/ui/tabs/labels/tests.rs::clicking_down_the_tab_finds_everything_it_offers`

### UT-A-06

In the Tools tab the plugins added and "Add a plugin…" are in a fold "Added by you", closed until it is opened, and open to begin with once a plugin has been added or is being added.

- `crates/volsa-app/src/ui/plugins/pressed_tests.rs::a_plugin_is_added_run_and_removed_by_pressing_the_buttons_in_order`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::the_plugins_added_are_folded_away_until_one_is_added`

### UT-A-07

Search finds every action moved into a fold; the line under its result says where it lives with the fold ("In the Measure tab, under More"), and choosing it runs it and opens that fold, so that what it did is in sight in its tab.

- `crates/volsa-app/src/ui/tabs/fold.rs::every_action_said_to_be_in_a_fold_is_one_in_the_list`
- `crates/volsa-app/src/ui/tabs/fold.rs::the_ways_of_drawing_labels_over_the_planes_are_under_more_and_others_are_not`
- `crates/volsa-app/src/ui/tabs/fold_tests.rs::an_action_found_in_a_fold_opens_it_and_says_where_it_is`

### UT-A-08

The help names what is under More as the window draws it, and says it is under More.

- `crates/volsa-app/src/ui/help/drawn_tests.rs::the_topics_name_each_control_as_the_window_draws_it`
- `crates/volsa-app/src/ui/help/drawn_tests.rs::the_width_and_level_are_the_boxes_marked_w_and_l_and_not_the_names_a_screen_reader_hears`

## UT-B: the slice's own menu (15 November 2026)

### UT-B-01

A right-click on a slice, without dragging, opens a menu that offers, in this order: Fit, Mirror across, Mirror down, Turn, Reset view, Auto brightness, Save this slice as a picture…, Show tags.

- `crates/volsa-app/src/ui/viewport/menu_tests.rs::a_right_click_on_a_slice_opens_its_menu_with_every_item`
- `crates/volsa-app/src/ui/viewport/menu_tests.rs::fit_and_reset_in_the_menu_do_what_their_actions_do`
- `crates/volsa-app/src/ui/viewport/menu_tests.rs::saving_and_the_tags_are_asked_of_the_window`

### UT-B-02

Dragging with the right button still sets the window and opens no menu.

- `crates/volsa-app/src/ui/viewport/menu_tests.rs::a_right_drag_sets_the_window_and_opens_no_menu`

### UT-B-03

Reset view puts the picture back as it was first shown: fitted (no zoom, no pan), not mirrored, not turned, with the Auto window, in grey (CM-10); the slice shown is kept.

- `crates/volsa-app/src/reducer/viewport_tests.rs::a_viewport_that_does_not_exist_is_ignored`
- `crates/volsa-app/src/reducer/viewport_tests.rs::resetting_puts_the_picture_back_fitted_unmirrored_unturned_with_the_automatic_window`
- `crates/volsa-app/src/ui/search/tests.rs::every_command_is_found_by_its_name_and_each_of_its_words`

### UT-B-04

Save this slice as a picture… asks where to save, offering the name `volsa-slice.png`, and writes the whole slice as it is shown: each pixel grey through the window (black at its low end and below, white at its high end and above), or in the map the scan is shown in, with its legend beneath (CM-09), or in its own colours for a slice stored in colour, mirrored and turned the way it is shown, one pixel of the file to each pixel of the slice.

- `crates/volsa-app/src/ui/saving/tests.rs::every_name_offered_for_a_saved_file_is_one_of_volsas_own`
- `crates/volsa-app/src/ui/viewport/picture_tests.rs::the_picture_goes_from_black_to_white_through_the_window`
- `crates/volsa-app/src/ui/viewport/picture_tests.rs::the_picture_is_mirrored_and_turned_as_shown`
- `crates/volsa-app/src/ui/viewport/picture_tests.rs::a_slice_in_colour_keeps_its_own_colours`

### UT-B-05

The saved picture holds nothing but pixels: no words over it and no text, time or other chunk in the file (only IHDR, IDAT and IEND), whether the patient's details are shown or not.

- `crates/volsa-app/src/ui/viewport/picture_tests.rs::the_saved_slice_holds_its_pixels_and_nothing_about_the_patient`

## UT-C: settings, keys and the rail (15 November 2026)

### UT-C-01

A Settings window opens from "Settings…" in the top bar's `⋯` menu and by Ctrl+, , over the pictures as About does, and closes with Esc.

- `crates/volsa-app/src/ui/access_tests.rs::the_states_walked_reach_the_buttons_that_used_to_be_drawn_by_hand`
- `crates/volsa-app/src/ui/settings/tests.rs::ctrl_comma_and_the_menu_ask_for_the_settings`
- `crates/volsa-app/src/ui/settings/tests.rs::the_window_is_drawn_only_while_open_with_each_heading_and_esc_closes_it`
- `crates/volsa-app/src/ui/settings/tests.rs::choosing_a_theme_asks_for_that_theme`
- `crates/volsa-app/src/ui/settings/tests.rs::choosing_a_size_asks_for_it`
- `crates/volsa-app/src/ui/settings/tests.rs::the_patients_left_switch_turns_the_convention_round`
- `crates/volsa-app/src/ui/size.rs::each_size_is_offered_and_choosing_one_gives_it`
- `crates/volsa-app/src/ui/top/tests.rs::the_menu_holds_settings_full_screen_the_log_and_about`

### UT-C-02

The top bar's theme button shows the theme in use and opens a menu of System, Light and Dark with that one marked; each asks for its own theme.

- `crates/volsa-app/src/ui/described_tests.rs::the_top_bar_names_its_buttons_for_a_screen_reader`
- `crates/volsa-app/src/ui/theme/tests.rs::the_themes_offered_are_the_systems_then_light_then_dark_and_the_systems_comes_first`
- `crates/volsa-app/src/ui/top/tests.rs::the_theme_button_opens_a_menu_of_the_three_themes_and_each_asks_for_its_own`

### UT-C-03

The `⋯` menu holds Settings…, Full screen, Where the log is and About, in that order, and nothing else: not the interface size, which is in Settings, and not "Show help", which the `?` beside it does.

- `crates/volsa-app/src/ui/top/tests.rs::the_menu_holds_settings_full_screen_the_log_and_about`

### UT-C-04

Ctrl+1 to Ctrl+5 show the tabs View, Measure, 3D, Labels and Tools, and M still shows Measure; S shows the slices, T the three planes and D the 3D view alone, while the scan has a 3D view; none of these keys was used before, the digits alone still set the viewports and Ctrl+0 is still the usual size.

- `crates/volsa-app/src/ui/commands/keys_tests.rs::s_t_and_d_arrange_the_pictures_as_slices_three_planes_and_3d`
- `crates/volsa-app/src/ui/commands/tests.rs::no_two_commands_share_a_key`
- `crates/volsa-app/src/ui/commands/tests.rs::the_help_lists_every_command_with_a_key`
- `crates/volsa-app/src/ui/commands/tests.rs::the_panel_is_folded_by_a_key_as_the_series_list_is_and_each_tab_is_shown_by_its_action`
- `crates/volsa-app/src/ui/help/tests.rs::the_list_of_keys_has_the_ones_for_measuring_and_the_screen`
- `crates/volsa-app/src/ui/help/tests.rs::the_list_is_whole_in_a_large_window_with_its_bar_still_drawn`

### UT-C-05

While a scan is listed and more than one view of slices is shown, the rail says above its scans, quietly and on as many lines as it needs, "Drag a scan onto a view to show it there."; with one view, the 3D view alone, or nothing to drag, it says nothing of dragging.

- `crates/volsa-app/src/ui/rail/hint_tests.rs::the_hint_is_said_while_there_is_more_than_one_view_to_drag_a_scan_to`
- `crates/volsa-app/src/ui/rail/hint_tests.rs::the_hint_is_quiet_above_the_cards_and_wraps_in_the_narrowest_rail`

### UT-C-06

A scan card's menu holds only "Show the file's tags"; showing the scan in the selected view is the card's own click.

- `crates/volsa-app/src/ui/help/wording_tests.rs::every_topic_has_a_title_some_words_and_at_most_six_short_sentences`
- `crates/volsa-app/src/ui/rail/card_tests.rs::a_cards_menu_shows_its_tags_and_nothing_a_click_does`

### UT-A-09

The tabs use the panel's width: sliders run as wide as the panel leaves beside their words; rows of buttons (brightness settings, picture, 3D looks and sides, measuring tools, undo and redo) share the width evenly, as many to a line as fit their widest words and balanced between lines (six as three and three); single switches and Play span the panel.

- `crates/volsa-app/src/ui/tabs/even.rs::buttons_share_a_line_as_far_as_they_fit_at_the_least_width`
- `crates/volsa-app/src/ui/tabs/view/about_tests.rs::the_sentences_wrap_within_the_narrowest_panel`

## ST: the stopwatch (design: 2026-12-02-volsa-stage-design.md, part 1)

### ST-01

Every frame of the window's thread is timed by phase: taking in the workers' reports and reducing them; upkeep (remembering the window, playback, the small pictures, a file's tags); the bars and the rail; the pictures (slices, planes and 3D); what was handed to the graphics card for them (slabs of a volume, labels, a slice, a curve); the tab panel; the notices, floating windows, keys and search; applying the frame's actions; and painting, which is what the frame took outside Volsa's own code, without the wait for the screen.

- `crates/volsa-app/src/stopwatch/tests.rs::each_lap_is_charged_to_its_phase_and_the_frame_is_their_sum`
- `crates/volsa-app/src/stopwatch/tests.rs::a_phase_met_twice_in_a_frame_is_charged_both_times`
- `crates/volsa-app/src/stopwatch/tests.rs::what_was_handed_to_the_card_is_taken_out_of_the_phase_it_happened_in`
- `crates/volsa-app/src/stopwatch/tests.rs::the_whole_of_a_frame_arrives_with_the_next_and_the_rest_is_painting`
- `crates/volsa-app/src/stopwatch/tests.rs::the_time_between_frames_is_nobodys`
- `crates/volsa-app/src/stopwatch/tests.rs::every_phase_has_its_own_name_in_plain_words`
- `crates/volsa-app/src/stopwatch/tests.rs::work_handed_to_the_card_is_timed_where_it_is_done_and_taken_once`
- `crates/volsa-app/src/ui/scene/gpu/tests.rs::the_bytes_of_a_preview_are_counted_with_what_is_handed_to_the_card`
- `crates/volsa-app/src/ui/scene/handed_tests.rs::a_volume_handed_over_as_the_scene_is_drawn_is_counted_with_the_uploads`
- `docs/measurements/2026-12-02-in-the-window.md`: Measurements: frames in the real window

### ST-02

The last 512 frames are kept, oldest first, in room made once: recording a frame, and summing the frames up, allocate nothing.

- `crates/volsa-app/src/stopwatch/tests.rs::only_the_last_frames_are_kept_oldest_first`
- `crates/volsa-app/src/stopwatch/tests.rs::recording_a_frame_takes_no_room_that_was_not_there_from_the_start`

### ST-03

From the frames kept: the usual frame (the median), the 99th in a hundred, the worst, how many took longer than 16.7 ms and than 33 ms, and for the worst frame the phase that took longest.

- `crates/volsa-app/src/stopwatch/tests.rs::the_summary_says_the_usual_the_99th_the_worst_and_how_many_were_over`
- `crates/volsa-app/src/stopwatch/tests.rs::a_frame_is_over_a_budget_only_when_it_is_longer`

### ST-04

A pass the interface draws again before showing it is part of the same frame; a frame begun and never drawn (a window out of sight) is kept as far as it got and is not given another frame's painting.

- `crates/volsa-app/src/stopwatch/tests.rs::a_frame_that_was_never_ended_is_kept_as_far_as_it_got_and_told_no_whole`
- `crates/volsa-app/src/stopwatch/tests.rs::a_pass_drawn_again_in_the_same_frame_is_the_same_frame`
- `crates/volsa-app/src/ui/watch.rs::a_pass_drawn_again_is_the_same_frame_and_the_whole_comes_with_the_next`

### ST-05

Timing asks for no frame: a window at rest stays at rest, with the speed line shown or not.

- `crates/volsa-app/src/ui/bars/tests.rs::the_speed_line_is_written_only_while_it_is_switched_on_and_asks_for_no_frame`

### ST-06

The speed line is one action, "Show or hide how long frames take", found in the search by "speed", "slow" and "frame" among other words, on no key.

- `crates/volsa-app/src/stopwatch/tests.rs::the_speed_line_says_the_usual_frame_and_the_worst_and_where_it_was`
- `crates/volsa-app/src/ui/bars/tests.rs::the_speed_line_is_written_only_while_it_is_switched_on_and_asks_for_no_frame`
- `crates/volsa-app/src/ui/capture/words_tests.rs::a_picture_can_ask_for_the_windows_and_lists_that_open_over_it`
- `crates/volsa-app/src/ui/search/tests.rs::every_command_is_found_by_its_name_and_each_of_its_words`
- `crates/volsa-app/src/ui/watch.rs::the_speed_line_is_off_until_it_is_switched_on_and_goes_off_again`
- `crates/volsa-app/src/ui/watch.rs::the_speed_line_is_one_action_found_by_the_words_of_someone_reporting_slowness`
- `docs/quality/usability.md`: Recorded check: what the stopwatch puts on screen (2026-12-02)

### ST-07

Started with `VOLSA_REHEARSE` set to the path of a file and a study on its command line, Volsa plays a fixed script once the scan it opens is on the screen and its volume on the graphics card: to the first slice and on a slice a frame to the last; the window changed in 120 small steps, back to where it was; the pointer across a slice; the 3D view alone, turned in 120 steps and left to come to rest; the three planes, the pointer across each and the position dragged across each; the slices again; and another series of the export shown, then the first again.

- `crates/volsa-app/src/ui/rehearse/tests.rs::the_script_goes_through_every_slice_one_at_a_time_and_leaves_things_as_it_found_them`
- `crates/volsa-app/src/ui/rehearse/tests.rs::every_stage_has_a_name_of_its_own_and_does_what_the_design_lists`
- `crates/volsa-app/src/ui/rehearse/tests.rs::nothing_is_played_until_the_scan_is_on_the_screen_and_its_volume_on_the_card`
- `crates/volsa-app/src/ui/rehearse/tests.rs::a_stage_that_shows_another_series_draws_until_that_series_is_shown`
- `crates/volsa-app/src/ui/rehearse/tests/pointer.rs::each_part_of_the_pictures_is_where_the_window_draws_it`
- `crates/volsa-app/src/ui/rehearse/tests/pointer.rs::the_pointer_is_moved_to_a_share_of_a_part_and_the_button_goes_down_or_up_there`
- `crates/volsa-app/src/ui/rehearse/tests/pointer.rs::the_pointer_stays_on_the_pictures_and_the_button_is_held_only_to_move_the_position`
- `crates/volsa-app/src/ui/rehearse/tests/pointer.rs::the_planes_take_the_scripts_pointer_as_they_take_a_persons`
- `docs/measurements/2026-12-02-in-the-window.md`: Measurements: frames in the real window

### ST-08

Each stage is summed up apart, the frames before the script as a stage of their own: how many frames, how long it lasted by the clock, the median, the 99th in a hundred, the worst, how many over 16.7 ms and over 33 ms, and the worst frame's longest phase; and the frames over the window's budget of 2 ms, the longest 24 at most, each with its parts; with them, the time from the window being made to the first slice shown and to the volume on the card.

- `crates/volsa-app/src/ui/rehearse/tests.rs::nothing_is_played_until_the_scan_is_on_the_screen_and_its_volume_on_the_card`
- `crates/volsa-app/src/ui/rehearse/tests.rs::each_frame_goes_to_the_stage_whose_step_it_drew`
- `crates/volsa-app/src/ui/rehearse/tests/file.rs::every_frame_over_the_budget_is_listed_with_its_parts_the_longest_first`

### ST-09

The file a rehearsal writes holds times, counts, the names of its stages and of the phases, the scan's dimensions and the graphics adapter's name, and nothing else: no path, no file's name and no tag of the scan.

- `crates/volsa-app/src/ui/rehearse/tests/file.rs::the_file_holds_times_counts_and_names_and_nothing_that_says_whose_scan_it_was`

### ST-10

A rehearsal, like a picture of the window, reads and writes none of what Volsa keeps between runs (preferences, places, annotations, the log).

- `crates/volsa-app/src/ui/rehearse/tests.rs::a_scan_with_no_volume_and_a_rehearsal_out_of_patience_write_what_they_have`
- `crates/volsa-app/src/ui/rehearse/tests.rs::a_rehearsal_is_asked_for_by_a_path_and_shows_and_keeps_nothing_between_runs`

### ST-11

For the made-up CT of 512 x 512 x 600 on a discrete card: a step through slices, a window change and a pointer move each take under 8 ms on the window's thread at the 99th frame in a hundred, and no frame takes over 33 ms anywhere in the rehearsal once the scan is on the card.

Not shown by a test, recorded check or measurement: its Notes say whether it is shown another way, such as by reading, or is not yet met.

## NV: the window never waits (design: 2026-12-02-volsa-stage-design.md, part 2)

### NV-01

The value under the pointer on a plane view, and on a slice on either side of a wipe's line, is that of the voxel the point lies in, and the window's thread reads nothing from disk for it and never waits for a slab: it reads the voxel from memory where its slab is there; of a volume put away on disk a worker reads the one number where it lies, no slab is brought back into memory, and the value is shown once the worker has said so (until then none is).

- `crates/volsa-app/src/session/away_value_tests.rs::the_scan_compared_put_away_is_read_by_a_worker_and_never_on_the_windows_thread`
- `crates/volsa-app/src/session/away_value_tests.rs::the_scan_shown_put_away_is_read_the_same_way`
- `crates/volsa-app/src/ui/planes/away_tests.rs::the_value_under_the_pointer_on_a_plane_is_read_by_a_worker_and_brings_no_slab_back`
- `crates/volsa-app/src/ui/planes/away_tests.rs::a_pointer_swept_across_a_plane_has_the_last_voxel_it_rested_on_read`
- `crates/volsa-core/src/held/away_tests.rs::a_volume_read_in_place_as_a_grid_gives_its_own_values_and_brings_nothing_back`
- `crates/volsa-core/src/held/away_tests.rs::a_value_read_in_memory_alone_never_asks_the_store_and_says_when_its_slab_is_away`

### NV-02

A click on the scan in the 3D view is answered by a worker, which follows the line of sight reading each value where it lies.

- `crates/volsa-app/src/session/surface_tests.rs::a_click_in_3d_on_a_volume_put_away_is_answered_by_a_worker_and_brings_nothing_back`
- `crates/volsa-app/src/ui/scene/click_tests.rs::a_click_on_the_scan_asks_a_worker_and_reads_nothing_of_a_volume_put_away`

### NV-03

Clicks in the 3D view are answered in the order they were made, and the tool in hand acts on each answer once: navigating, the position moves there, and the second click of a double-click also puts it in the middle; the marker places a marker; the ruler takes two answers, one for each end, and a click that met nothing leaves it open and says so.

- `crates/volsa-app/src/session/surface_tests.rs::clicks_are_answered_in_the_order_they_were_made`
- `crates/volsa-app/src/session/surface_tests.rs::a_click_on_a_series_whose_volume_is_not_kept_is_answered_with_no_surface`
- `crates/volsa-app/src/ui/scene/click_tests.rs::with_no_volume_yet_a_click_with_the_marker_says_there_is_no_surface_at_once`
- `crates/volsa-app/src/ui/scene/click_tests.rs::the_answers_to_two_clicks_with_the_ruler_make_one_ruler_between_them`
- `crates/volsa-app/src/ui/scene/click_tests.rs::an_answer_places_a_marker_or_moves_the_position_and_a_double_click_centres_it`

### NV-04

An answer to a click made on a series the 3D view no longer shows, or with a tool no longer in hand, places nothing and is let go.

- `crates/volsa-app/src/reducer/surface.rs::a_click_is_handed_to_a_worker_with_its_number_series_and_tool`
- `crates/volsa-app/src/reducer/surface.rs::answers_wait_in_order_until_the_window_has_acted_on_them`
- `crates/volsa-app/src/reducer/surface.rs::an_answer_for_another_series_or_another_tool_places_nothing`
- `crates/volsa-app/src/ui/scene/click_tests.rs::an_answer_that_waited_while_the_tool_changed_places_nothing_and_is_let_go`

### NV-05

A volume whose slices the viewports do not draw from the graphics card (one volume of several, or a series in colour) is not put away on disk when the card holds it: its slices would be read from disk on the window's thread at every step.

- `crates/volsa-app/src/reducer/scene_tests.rs::a_volume_whole_on_the_card_has_its_values_put_away_and_a_halved_one_keeps_them`
- `crates/volsa-app/src/reducer/volumes_tests.rs::one_volume_of_several_whole_on_the_card_keeps_its_values_in_memory`

### NV-06

The Auto, Soft and Hard windows of a slice are worked out from one count of its values, and are the windows each preset's own count gave, to the bit, for unsigned, signed, rescaled and 32-bit values, for values far outside the rest, and for a slice with nothing to count.

- `crates/volsa-volume/src/auto_window/together_tests.rs::made_up_slices_get_the_windows_they_got_before`
- `crates/volsa-volume/src/auto_window/together_tests.rs::any_slice_of_stored_numbers_gets_the_windows_it_got_before`
- `crates/volsa-volume/src/histogram.rs::the_ends_found_in_one_pass_are_those_found_one_at_a_time`

### NV-07

The windows of the slices of the volume kept are remembered by slice: stepping back to a slice already seen says the same windows and works nothing out.

- `crates/volsa-app/src/worker/shown/tests.rs::a_step_back_to_a_slice_already_seen_works_nothing_out_and_says_the_same_windows`
- `crates/volsa-app/src/worker/shown/tests.rs::the_windows_remembered_are_those_of_one_volume_and_not_of_the_next`

### NV-08

Windows asked for a slice that a newer step has overtaken, and that no viewport shows any more, are not worked out.

- `crates/volsa-app/src/worker/shown/tests.rs::windows_asked_for_a_slice_stepped_past_are_not_worked_out`

### NV-09

While an export is indexed, its progress is said at once for the first file, then about ten times a second at most (and no sooner than four times as long as the last report took to make), and once at the end; each report is handed over whole and none is copied for the window.

- `crates/volsa-dicom/src/index/pace.rs::the_first_report_is_due_at_once_and_the_next_a_tenth_of_a_second_on`
- `crates/volsa-dicom/src/index/pace.rs::a_report_that_was_slow_to_make_puts_the_next_off_four_times_as_long`
- `crates/volsa-dicom/src/index/pace.rs::a_pace_of_every_report_is_always_due`
- `crates/volsa-dicom/src/index/pace_tests.rs::a_few_thousand_headers_are_reported_by_the_clock_and_indexed_as_before`
- `crates/volsa-dicom/src/index/threads_tests.rs::an_index_read_on_several_threads_is_the_same_index`

### NV-10

While the volume of a series is being built, a slice already decoded into it is shown from it: a worker copies it out, and it is held and announced as a decoded slice is, with its own windows.

- `crates/volsa-app/src/worker/frames/build_tests.rs::a_slice_already_in_the_volume_being_built_is_shown_from_it_and_not_decoded_again`

### NV-11

A volume the graphics card turns down is not made smaller on the window's thread.

- `crates/volsa-app/src/ui/scene/refused_tests.rs::a_volume_the_device_turns_down_waits_for_a_smaller_copy_and_is_not_halved_here`
- `crates/volsa-app/src/ui/scene/refused_tests.rs::a_volume_that_cannot_be_made_smaller_is_not_said_to_be_on_its_way`
- `crates/volsa-app/src/worker/card.rs::a_worker_makes_the_copy_halved_once_more_than_the_card_turned_down_and_says_so`
- `crates/volsa-app/src/worker/card.rs::what_cannot_be_made_smaller_is_said_and_a_volume_no_longer_kept_gets_no_copy`

## NW: the window's thread hands data to the card without doing the heavy work (2 December 2026)

### NW-01

While a volume is handed to the card the window's thread reads no slab of it, in memory or put away on disk, converts no value and does not look for the smallest and largest: a thread of the hand-over's own makes each slab ready as the texels the texture stores, one slab ahead, and never touches the card.

- `crates/volsa-render/src/offscreen_scene/paced_tests.rs::the_thread_that_draws_reads_no_slab_that_has_been_put_away`
- `crates/volsa-render/src/offscreen_scene/paced_tests.rs::a_step_with_no_slab_ready_hands_nothing_over_and_does_not_wait`
- `crates/volsa-render/src/upload/feed/tests.rs::slabs_put_away_are_read_back_by_the_feed_and_come_out_the_same`
- `crates/volsa-render/src/upload/feed/tests.rs::asking_for_a_slab_never_waits_and_a_feed_let_go_lets_its_volume_go`
- `crates/volsa-render/src/upload/feed/tests.rs::a_slab_never_put_comes_with_no_texels`

### NW-02

In one frame the window's thread hands the card at most 16 MiB of a volume, in whole slices, and one slice at least however large; labels new to the card are handed over under the same figure and in the frames a volume leaves free, so that one frame hands over one frame's bytes.

- `crates/volsa-app/src/ui/labels/held_tests.rs::labels_new_to_the_device_are_handed_over_a_slice_a_frame_and_drawn_only_once_whole`
- `crates/volsa-app/src/ui/scene/card/tests.rs::a_volume_the_device_turned_down_takes_no_frame_until_a_smaller_copy_is_offered`
- `crates/volsa-app/src/ui/scene/card/tests.rs::a_volume_turned_down_for_good_takes_no_frame`
- `crates/volsa-render/src/offscreen_scene/held_tests.rs::paced_hand_over_finishes_in_steps`
- `crates/volsa-render/src/offscreen_scene/label_paced_tests.rs::no_step_of_labels_hands_over_more_than_it_is_allowed_and_one_slice_at_least`
- `crates/volsa-render/src/offscreen_scene/paced_tests.rs::no_step_hands_over_more_than_it_is_allowed_and_one_slice_at_least`

### NW-03

What the card holds after such a hand-over is, to the bit, what it held when the window's thread made the texels itself: for volumes held as unsigned, signed and 32-bit numbers, in one texture or several, whatever the bytes a step, in slabs kept in memory or put away.

- `crates/volsa-render/src/offscreen_scene/paced_tests.rs::the_device_holds_the_texels_it_held_when_the_drawing_thread_made_them`
- `crates/volsa-render/src/offscreen_scene/paced_tests.rs::the_blocks_of_largest_values_do_not_depend_on_the_bytes_a_step`
- `crates/volsa-render/src/upload/feed/tests.rs::slabs_come_in_order_as_the_texels_the_drawing_thread_used_to_make`
- `crates/volsa-render/src/upload/feed/tests.rs::the_largest_value_in_each_block_comes_with_the_last_slab_when_it_is_gathered`

### NW-04

A label set is handed to the card a little each frame and nothing draws from it, on a plane, a slice or in 3D, before its last slice is there; the blocks that hold no part are found from the whole set.

- `crates/volsa-app/src/ui/labels/held_tests.rs::labels_new_to_the_device_are_handed_over_a_slice_a_frame_and_drawn_only_once_whole`
- `crates/volsa-app/src/ui/labels/held_tests.rs::another_set_takes_the_place_of_one_still_on_its_way`
- `crates/volsa-render/src/offscreen_scene/label_paced_tests.rs::labels_handed_over_a_little_a_step_are_the_labels_handed_over_at_once`
- `crates/volsa-render/src/offscreen_scene/label_paced_tests.rs::labels_are_given_to_draw_from_only_with_their_last_slice`

### NW-05

The preview of a long series is made ready for the card by the worker that makes it: its values as the card holds them, and the largest in each block.

- `crates/volsa-app/src/ui/scene/gpu/tests.rs::a_preview_a_worker_made_ready_is_drawn_until_it_is_given_up`
- `crates/volsa-app/src/worker/held/tests.rs::a_preview_is_kept_for_the_window_until_the_volume_is`
- `crates/volsa-app/src/worker/preview.rs::a_preview_is_made_ready_whole_unless_it_is_more_than_a_frame_hands_the_card`
- `crates/volsa-render/src/offscreen_scene/tests.rs::a_volume_made_ready_beforehand_draws_the_same_picture`

### NW-06

The window's thread never waits for the card to time a picture: one to be timed is handed over, and its time is taken in at a later frame, from the card's own stamps of the start and end of the pass where it gives them, otherwise by the clock from the handing over, with the card idle, to its saying it is done.

- `crates/volsa-app/src/device.rs::a_card_is_asked_for_stamps_to_time_its_pictures_by_and_software_graphics_are_not`
- `crates/volsa-app/src/ui/scene/timed/tests.rs::a_picture_in_full_is_timed_without_waiting_and_the_moving_scene_is_paced_by_its_time`
- `crates/volsa-app/src/ui/scene/timed/tests.rs::pictures_in_full_are_timed_again_every_so_often_and_after_a_coarser_one`
- `crates/volsa-app/src/ui/scene/timed/tests.rs::a_time_on_its_way_when_the_volume_changes_is_dropped_when_it_comes`
- `crates/volsa-app/src/ui/scene/timed/tests.rs::a_picture_the_card_gives_up_without_a_time_is_a_try_and_the_tries_come_to_an_end`
- `crates/volsa-render/src/offscreen_scene/timing_tests.rs::a_picture_is_timed_without_waiting_for_it_by_the_devices_stamps_or_by_the_clock`
- `crates/volsa-render/src/offscreen_scene/timing_tests.rs::a_lost_device_is_not_waited_for_and_gives_no_time`
- `crates/volsa-render/src/timing/tests.rs::work_is_always_handed_over_and_timed_by_the_clock_only_when_the_device_was_idle`
- `crates/volsa-render/src/timing/tests.rs::a_device_never_heard_from_gives_no_time_and_keeps_nothing_waiting`
- `crates/volsa-render/src/timing/tests.rs::ticks_of_a_devices_stamps_are_turned_into_a_time`

### NW-07

What the first scan needs built on the card is built before it is opened and not at its first use: what finds the largest value in each block of a volume, what makes the curve for smooth planes and what finds the blocks of labels that hold no part, a piece a frame from the window's second frame on, the first frame being drawn as soon as before; the preview is drawn with the volume's own compiled shader.

- `crates/volsa-app/src/ui/scene/card/tests.rs::building_ahead_asks_for_frames_until_all_is_built_and_for_the_light_only_while_lit`
- `crates/volsa-app/src/ui/scene/gpu/tests.rs::what_the_first_scan_needs_is_built_a_piece_a_frame_after_the_first_frame`
- `crates/volsa-app/src/ui/scene/gpu/tests.rs::what_a_lit_picture_needs_is_built_a_piece_at_a_time_apart_from_the_rest`
- `crates/volsa-app/src/ui/scene/gpu/tests.rs::a_preview_a_worker_made_ready_is_drawn_until_it_is_given_up`
- `crates/volsa-render/src/volume_pipeline/ahead.rs::what_the_device_works_out_is_built_a_piece_at_a_time_before_a_volume_needs_it`
- `crates/volsa-render/src/volume_pipeline/ahead.rs::what_a_lit_picture_needs_is_built_once_ahead_and_shared_with_the_shader`
- `crates/volsa-render/src/volume_pipeline/ahead.rs::a_pipeline_sharing_the_shader_draws_the_same_picture_and_holds_its_own_volume`
- `docs/measurements/2026-12-02-uploads.md`: Measurements: handing a scan to the card from ready bytes

### NW-08

A saved picture's file, of the 3D view or of a slice, is made and written by a worker, which says how it went; the window says "Saving…" meanwhile.

- `crates/volsa-app/src/ui/saving/tests.rs::a_saved_picture_of_the_scene_is_the_same_whether_patient_details_are_shown_or_not`
- `crates/volsa-app/src/ui/scene/card/tests.rs::a_volume_is_waited_for_while_it_or_a_smaller_copy_is_coming_and_not_when_none_can`
- `crates/volsa-app/src/ui/scene/export/tests.rs::a_picture_is_made_into_its_file_on_a_worker_which_says_when_it_is_saved`

## CM: colour and invert (2 December 2026; design: 2026-12-02-volsa-stage-design.md)

### CM-01

The graphics card holds one colour table for the window's device: a texture of 256 colours to a row and a row to each map, made once and shared.

- `crates/volsa-render/src/offscreen/colour_tests.rs::a_slice_in_a_map_shows_each_value_in_the_colour_of_its_share_of_the_window`
- `crates/volsa-render/src/offscreen/colour_tests.rs::the_bar_shows_a_map_from_the_low_end_of_the_window_to_the_high_as_the_table_has_it`
- `crates/volsa-render/src/offscreen/colour_tests.rs::a_bar_never_set_draws_nothing`
- `crates/volsa-render/src/offscreen_scene/colour_tests.rs::a_plane_in_a_map_shows_each_value_in_the_colour_of_its_share_of_the_window`

### CM-02

Grey is how every scan is first shown, and a picture in grey is the picture Volsa drew before it had colour, to the last bit: the shaders write a value's share of the window as its grey, as they always did, and read no table for it.

- `crates/volsa-render/src/colour/tests.rs::grey_is_the_default_and_its_entries_are_the_greys_a_slice_has_always_had`
- `crates/volsa-render/src/offscreen/colour_tests.rs::grey_is_drawn_to_the_bit_as_it_was_before_there_was_colour`
- `crates/volsa-render/src/offscreen/colour_tests.rs::whole_shares_of_the_window_are_their_own_greys_exactly`
- `crates/volsa-render/src/offscreen_scene/colour_tests.rs::grey_planes_are_drawn_to_the_bit_as_they_were_before_there_was_colour`

### CM-03

Besides grey there are four maps, each worked out from a few stated numbers and taken from no published table: Warm (black, through red and yellow, to white), Dusk (dark violet, through pink and orange, to pale yellow), Sea (dark purple, through blue and green, to light yellow) and Blue to red (blue, through a pale grey at the middle of the window, to red).

- `crates/volsa-render/src/colour/tests.rs::the_maps_are_in_the_order_of_their_rows_with_plain_names_of_their_own`
- `crates/volsa-render/src/colour/tests.rs::no_entry_of_any_map_is_outside_what_a_screen_shows`
- `crates/volsa-render/src/colour/tests.rs::lightness_rises_by_the_same_step_at_every_entry_of_an_even_map`
- `crates/volsa-render/src/colour/tests.rs::no_map_jumps_between_one_entry_and_the_next`
- `crates/volsa-render/src/colour/tests.rs::the_even_maps_are_in_colour_and_warm_runs_from_black_through_red_and_yellow_to_white`
- `crates/volsa-render/src/colour/tests.rs::the_two_ended_map_is_the_same_either_side_of_a_pale_middle`

### CM-04

Invert reads a map the other way round: the low end of the window in the colour of the high end.

- `crates/volsa-render/src/colour/tests.rs::a_colour_is_read_between_entries_backwards_when_inverted_and_held_to_the_window`
- `crates/volsa-render/src/offscreen/colour_tests.rs::inverting_turns_grey_round_and_needs_no_new_upload`
- `crates/volsa-render/src/offscreen/colour_tests.rs::outside_the_image_is_black_in_every_colour`
- `crates/volsa-render/src/offscreen_scene/colour_tests.rs::beyond_the_volume_a_plane_is_black_in_every_colour`

### CM-05

One convention everywhere: the colours are the scan's, not a view's.

- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::a_scan_is_grey_until_a_map_is_chosen_and_then_every_picture_of_it_is_in_that_map`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::invert_turns_the_map_round_and_back_and_a_new_map_stays_inverted`
- `crates/volsa-render/src/offscreen_scene/colour_tests.rs::a_value_is_the_same_colour_in_a_plane_a_slice_from_the_volume_and_a_slice_of_its_own`
- `docs/quality/usability.md`: Recorded check: colour and invert (2026-12-02)

### CM-06

The View tab has, under Brightness, a part headed Colour: a button for each map, the one in use drawn pressed, and the switch "Invert the colours".

- `crates/volsa-app/src/ui/capture/words_tests.rs::a_picture_can_ask_for_a_colour_map_and_for_it_inverted`
- `crates/volsa-app/src/ui/commands/colour_tests.rs::each_map_is_an_entry_of_the_view_tab_that_shows_the_scan_in_it`
- `crates/volsa-app/src/ui/commands/colour_tests.rs::every_map_but_grey_says_that_it_is_a_way_of_looking_and_where_its_values_are`
- `crates/volsa-app/src/ui/commands/colour_tests.rs::invert_is_an_entry_with_the_key_i_that_turns_the_colours_of_the_active_viewport`
- `crates/volsa-app/src/ui/commands/colour_tests.rs::the_colours_are_found_by_the_words_a_person_would_look_for`
- `crates/volsa-app/src/ui/commands/tests.rs::no_two_commands_share_a_key`
- `crates/volsa-app/src/ui/commands/tests.rs::the_help_lists_every_command_with_a_key`
- `crates/volsa-app/src/ui/help/drawn_tests.rs::the_topics_name_each_control_as_the_window_draws_it`
- `crates/volsa-app/src/ui/search/tests.rs::every_command_is_found_by_its_name_and_each_of_its_words`
- `crates/volsa-app/src/ui/tabs/view/colour/tests.rs::the_maps_and_invert_are_under_brightness_and_above_orientation`
- `crates/volsa-app/src/ui/tabs/view/colour/tests.rs::a_map_pressed_shows_the_scan_of_the_active_viewport_in_it`
- `crates/volsa-app/src/ui/tabs/view/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`

### CM-07

A picture stored in colour is drawn in its own colours and is offered no map: its buttons and Invert are greyed and say "This picture is stored in its own colours, so no colour map fits it.", the key does nothing, the state takes no colour for it, and none kept for it is taken up.

- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::a_picture_stored_in_colour_takes_no_map_and_is_never_inverted`
- `crates/volsa-app/src/ui/commands/colour_tests.rs::a_picture_stored_in_colour_is_offered_no_map_and_says_why`
- `crates/volsa-app/src/ui/tabs/view/colour/tests.rs::for_a_picture_stored_in_colour_the_buttons_are_there_and_do_nothing`

### CM-08

Every picture shown in anything but plain grey carries a legend in its bottom right corner: the map as a bar from the colour of the window's low end to that of its high end, drawn on the card from the table itself; the values at the two ends, which are the ends of the window written as the window's own numbers are, in the scan's unit; and the map's name, with ", inverted" when it is.

- `crates/volsa-app/src/ui/legend/tests.rs::plain_grey_has_no_legend_and_everything_else_has_one`
- `crates/volsa-app/src/ui/legend/tests.rs::the_ends_are_the_ends_of_the_window_written_as_the_window_is_in_the_scans_unit`
- `crates/volsa-app/src/ui/legend/tests.rs::the_legend_names_the_map_and_says_when_it_is_inverted`
- `crates/volsa-app/src/ui/legend/tests.rs::the_legend_is_written_in_the_pictures_ink_inside_the_corner_it_is_given`
- `crates/volsa-app/src/ui/planes/legend.rs::a_plane_in_colour_has_its_legend_in_the_corner_above_the_scale_bar_and_grey_has_none`
- `crates/volsa-app/src/ui/viewport/tests.rs::a_slice_in_colour_has_its_legend_above_the_window_and_one_in_grey_has_none`
- `crates/volsa-render/src/offscreen/colour_tests.rs::the_bar_shows_a_map_from_the_low_end_of_the_window_to_the_high_as_the_table_has_it`

### CM-09

A slice saved as a picture is in the colours it is shown in, and in anything but plain grey has a band of pixels beneath it: the map's bar with a line round it, under its ends the same two values the legend shows, and beneath them the map's name with "inverted" when it is, in capitals 5 pixels by 7 drawn for the purpose (a character with no letter is a box).

- `crates/volsa-app/src/ui/viewport/picture/band/tests.rs::the_band_is_under_the_slice_which_is_left_as_it_was`
- `crates/volsa-app/src/ui/viewport/picture/band/tests.rs::the_bar_runs_from_the_low_end_of_the_window_to_the_high_as_the_map_has_it`
- `crates/volsa-app/src/ui/viewport/picture/band/tests.rs::the_values_at_the_ends_and_the_maps_name_are_written_in_the_pixels`
- `crates/volsa-app/src/ui/viewport/picture/band/tests.rs::a_slice_too_narrow_for_the_words_is_widened_and_the_words_are_whole`
- `crates/volsa-app/src/ui/viewport/picture/band/tests.rs::a_larger_slice_has_larger_letters`
- `crates/volsa-app/src/ui/viewport/picture/letters.rs::a_figure_is_drawn_as_it_is_read`
- `crates/volsa-app/src/ui/viewport/picture/letters.rs::no_two_letters_are_alike_and_every_figure_and_capital_has_one`
- `crates/volsa-app/src/ui/viewport/picture/letters.rs::a_small_letter_is_its_capital_and_what_has_no_letter_is_a_box`
- `crates/volsa-app/src/ui/viewport/picture/letters.rs::text_is_as_wide_as_its_letters_and_scales_whole`
- `crates/volsa-app/src/ui/viewport/picture_tests.rs::the_picture_goes_from_black_to_white_through_the_window`
- `crates/volsa-app/src/ui/viewport/picture_tests.rs::a_slice_saved_in_colour_is_in_its_colours_with_its_legend_beneath_and_grey_is_as_before`

### CM-10

A scan's colours are kept with the place it was left at (LO-01) and taken up when it is opened again: the map as a number that a map keeps for ever, and whether it was inverted.

- `crates/volsa-app/src/places/colour.rs::every_map_has_a_number_of_its_own_that_reads_back_as_the_map`
- `crates/volsa-app/src/places/colour.rs::a_place_kept_before_there_were_maps_still_opens_in_grey`
- `crates/volsa-app/src/places/colour.rs::a_place_is_written_with_its_map_as_a_number_and_reads_back_as_it_was`
- `crates/volsa-app/src/places/colour.rs::a_map_this_volsa_does_not_know_is_read_as_grey_and_the_rest_of_the_place_is_kept`
- `crates/volsa-app/src/places/kept/tests.rs::the_file_holds_keys_and_numbers_and_nothing_else`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::reset_view_shows_the_scan_in_grey_again`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::the_next_volume_of_a_scan_is_coloured_as_the_one_it_was_stepped_from`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::opening_another_export_forgets_the_colours_chosen`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::a_scans_colours_are_written_with_its_place_and_taken_up_when_it_is_opened_again`
- `crates/volsa-app/src/reducer/viewport/colour/tests.rs::what_is_kept_does_not_undo_colours_chosen_before_it_was_read`

### CM-11

What is drawn over a picture keeps its own colours and can be read on every map: the lines round labelled parts, and the veins, are drawn in the parts' colours over the map, and a filled part is tinted from the colour beneath as it is in grey; words over a picture have dark copies all round them, and the scale bars, the legend's bar and the lines of measurements a dark line beneath, so that they show where a map, or Invert, makes the picture light.

- `crates/volsa-app/src/ui/pen.rs::the_edge_letters_and_the_scale_bar_are_the_same_colours_in_both_themes`
- `crates/volsa-app/src/ui/planes/tests.rs::the_value_is_written_in_the_top_right_corner_of_a_panel_and_nothing_without_one`
- `crates/volsa-render/src/offscreen/colour_tests.rs::labels_keep_their_own_colours_over_every_map`
- `crates/volsa-render/src/offscreen_scene/colour_tests.rs::labels_keep_their_own_colours_over_a_plane_in_every_map`
- `docs/quality/usability.md`: Recorded check: colour and invert (2026-12-02)

## LT: lit 3D (design: 2026-12-02-volsa-lit-3d-design.md)

### LT-01

In even light the Surface look is the picture it was before there was a choice of light, to the pixel: from each side, turned, at coarse steps, with empty blocks stepped over, cut open and with the slice drawn in it, on a graphics card and on software graphics.

- `crates/volsa-render/src/offscreen_scene/even_tests.rs::even_light_is_the_surface_look_as_it_was_to_the_pixel`
- `crates/volsa-render/src/offscreen_scene/even_tests.rs::even_light_is_the_surface_look_as_it_was_on_a_device_emulated_in_software`
- `crates/volsa-render/src/offscreen_scene/even_tests.rs::the_function_that_draws_every_picture_but_a_lit_one_is_word_for_word_what_it_was`

### LT-02

The light changes nothing but the Surface look: the see-through and brightest-value looks are as they were whatever the light, the Parts look keeps its own lighting, and a point picked in the 3D view is the same in either light.

- `crates/volsa-app/src/ui/scene/captions/lit_tests.rs::in_even_light_and_in_the_other_looks_nothing_is_lit_and_nothing_is_said`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::the_other_looks_are_not_sharpened`
- `crates/volsa-render/src/light/tests.rs::only_a_surface_is_lit`
- `crates/volsa-render/src/offscreen_scene/even_tests.rs::the_see_through_and_brightest_value_looks_are_as_they_were_whatever_the_light`
- `crates/volsa-render/src/offscreen_scene/lit_tests.rs::a_point_picked_in_the_3d_view_is_the_same_in_either_light`

### LT-03

A lit surface is lit from the upper left of the picture, a little in front: the side towards the light is brighter than the side away.

- `crates/volsa-render/src/light/tests.rs::even_light_gives_the_shader_nothing_but_zeros`
- `crates/volsa-render/src/light/tests.rs::the_light_stands_up_to_the_left_and_towards_the_viewer`
- `crates/volsa-render/src/light/tests.rs::the_light_turns_with_the_view`
- `crates/volsa-render/src/offscreen_scene/lit_tests.rs::the_side_towards_the_light_is_brighter_than_the_side_away`
- `crates/volsa-render/src/offscreen_scene/lit_tests.rs::nothing_the_side_light_misses_is_black`

### LT-04

What stands between a surface and the light throws a shadow on it: a ball held before a wall darkens the wall behind it, as the light goes, and no pixel elsewhere.

- `crates/volsa-render/src/light/tests.rs::a_lit_picture_says_which_it_is_and_how_far_its_lines_go`
- `crates/volsa-render/src/offscreen_scene/shadow_tests.rs::a_ball_held_before_a_wall_darkens_the_wall_behind_it_and_not_elsewhere`
- `crates/volsa-render/src/offscreen_scene/shadow_tests.rs::a_surface_does_not_shade_itself`
- `crates/volsa-render/src/offscreen_scene/shadow_tests.rs::what_a_cut_removes_throws_no_shadow`
- `crates/volsa-render/src/offscreen_scene/shadow_tests.rs::stepping_over_empty_blocks_leaves_the_shadow_as_it_is`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::a_shadow_has_a_soft_edge_once_it_has_sharpened`

### LT-05

Hollows are darker: the floor of a pit is darker than open surface of the same value facing the same way, where the side light reaches both, and is not black; with no pit the two are alike.

- `crates/volsa-render/src/light/tests.rs::in_a_small_volume_the_lines_that_look_for_hollows_still_go_some_voxels`
- `crates/volsa-render/src/offscreen_scene/hollow_tests.rs::the_floor_of_a_pit_is_darker_than_open_surface_of_the_same_value`
- `crates/volsa-render/src/offscreen_scene/hollow_tests.rs::a_hollow_is_darker_but_not_black`

### LT-06

A still, lit view is drawn 48 times, each picture counted into an average on the card, and then no more: after the 48th nothing asks the window to draw again, and no picture of the scene is drawn while nothing changes.

- `crates/volsa-app/src/ui/scene/rest_tests.rs::a_lit_view_built_ahead_handed_over_and_sharpened_ends_up_asking_for_no_more_frames`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::a_still_view_is_drawn_48_times_and_then_asks_for_no_more`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::the_device_draws_48_pictures_of_a_still_view_and_then_none_until_it_changes`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::the_window_is_asked_to_draw_again_while_a_still_view_sharpens_and_not_once_it_has`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::a_lit_view_is_unfinished_from_when_it_moves_until_its_last_picture`

### LT-07

Any change starts the pictures again from the first: the view, the window, a cut, the look or the light, the size the scene is laid out at, the size of its picture, and another volume or picture on the card.

- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::any_change_starts_the_pictures_again_from_the_first`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::a_change_part_way_starts_again_too`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::a_moving_view_is_the_first_picture_alone`

### LT-08

The picture after 48 differs from the picture after 24 by less than three quarters of a grey level of 255 on the whole and by no more than sixteen at any pixel, while one picture alone is speckled where the average is smooth.

- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::the_picture_after_48_differs_little_from_the_picture_after_24`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::one_picture_is_speckled_and_the_average_is_smooth`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::drawn_straight_into_a_pass_the_volume_is_in_even_light_whatever_the_scene_says`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::a_device_emulated_in_software_draws_the_lit_picture_too`

### LT-09

A lit picture takes no memory on the card but the one average, eight bytes for each pixel of the picture, which a picture of another size replaces and even light gives back.

- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::the_device_draws_48_pictures_of_a_still_view_and_then_none_until_it_changes`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::the_average_takes_eight_bytes_a_pixel_and_nothing_until_a_lit_picture_is_drawn`

### LT-10

The pacing's choices are unchanged for the same times: a scene that is not lit is drawn, moving and still, exactly as finely as before.

- `crates/volsa-app/src/ui/scene/gpu/tests.rs::the_card_is_timed_over_a_lit_picture_in_full_and_not_over_one_with_rough_shadows`
- `crates/volsa-app/src/ui/scene/sharpen/pace_tests.rs::a_scene_that_is_not_lit_is_paced_as_it_always_was`
- `crates/volsa-app/src/ui/scene/sharpen/pace_tests.rs::a_moving_lit_picture_gives_up_fine_shadows_before_it_is_drawn_smaller`
- `crates/volsa-app/src/ui/scene/sharpen/pace_tests.rs::a_still_lit_picture_is_drawn_as_finely_as_fits_a_sixtieth_of_a_second`
- `crates/volsa-app/src/ui/scene/timed/tests.rs::a_lit_picture_is_timed_apart_from_an_even_one_and_not_at_all_with_rough_shadows`
- `crates/volsa-render/src/light/tests.rs::a_rough_picture_follows_fewer_steps_as_far`
- `docs/measurements/2026-12-02-lit-3d.md`: Measurements: lit 3D

### LT-11

The 3D tab has Light, with Lit and Even, each an action of the list; the one in use is not asked for again; L switches between them.

- `crates/volsa-app/src/ui/commands/keys_tests.rs::l_switches_the_light_between_lit_and_even_and_back`
- `crates/volsa-app/src/ui/tabs/scene/tests.rs::the_tab_offers_each_thing_once_from_top_to_bottom`
- `crates/volsa-app/src/ui/tabs/scene/tests.rs::the_light_in_use_is_not_asked_for_again_and_only_the_surface_look_is_offered_one`

### LT-12

The choice of light is the person's: lit as Volsa first starts, kept between runs in the preferences as `lit` or `even`, and kept when another scan or another folder is opened.

- `crates/volsa-app/src/card.rs::software_graphics_start_in_even_light_and_a_card_as_the_person_left_it`
- `crates/volsa-app/src/prefs/light_tests.rs::the_light_starts_lit_and_is_kept_as_the_person_leaves_it`
- `crates/volsa-app/src/prefs/light_tests.rs::a_run_starts_in_the_light_the_run_before_left`
- `crates/volsa-app/src/prefs/light_tests.rs::a_file_that_says_nothing_of_the_light_or_something_else_is_lit`
- `crates/volsa-app/src/prefs/light_tests.rs::the_light_stays_the_persons_choice_when_another_scan_or_folder_is_opened`

### LT-13

A lit picture says "Lit from the upper left in one pale tone: shadows are drawn, not measured." in its corner: on the screen, among the scene's words, and in a saved picture and each picture of a saved turntable, written into its top left corner with a dark copy behind.

- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`
- `crates/volsa-app/src/ui/scene/captions/lit_tests.rs::a_lit_surface_is_drawn_sharpened_and_says_that_its_shadows_are_drawn`
- `crates/volsa-app/src/ui/scene/captions/lit_tests.rs::in_even_light_and_in_the_other_looks_nothing_is_lit_and_nothing_is_said`
- `crates/volsa-app/src/ui/scene/captions/lit_tests.rs::a_scene_with_nothing_to_draw_says_nothing_of_its_light`
- `crates/volsa-app/src/ui/scene/stamp/tests.rs::a_lit_picture_says_so_in_its_top_left_corner_and_an_even_one_is_left_as_drawn`
- `crates/volsa-app/src/ui/scene/stamp/tests.rs::the_words_can_be_read_over_a_white_picture_too`
- `crates/volsa-app/src/ui/scene/stamp/tests.rs::in_a_narrow_picture_the_words_are_broken_into_lines_and_nothing_falls_outside`
- `crates/volsa-app/src/ui/scene/stamp/tests.rs::the_words_are_whole_in_the_smallest_picture_the_scene_is_laid_out_at`

### LT-14

A lit picture that is saved is the sharpened one, the average of all 48, and not one speckled picture; each picture of a lit turntable is the average of 16.

- `crates/volsa-app/src/ui/scene/export/tests.rs::each_picture_of_a_lit_turntable_is_sharpened_and_an_even_one_is_left_even`
- `crates/volsa-app/src/ui/scene/saved/tests.rs::a_lit_picture_is_drawn_for_saving_a_picture_a_frame_and_is_the_sharpened_one`
- `crates/volsa-app/src/ui/scene/saved/tests.rs::a_picture_that_is_not_lit_is_drawn_for_saving_at_once`
- `crates/volsa-app/src/ui/scene/saved/tests.rs::another_picture_or_another_volume_part_way_starts_again_from_the_first`
- `crates/volsa-app/src/ui/scene/saved/tests.rs::a_picture_part_way_drawn_is_still_to_be_saved_and_is_finished_before_the_next`
- `crates/volsa-app/src/ui/scene/sharpen/tests.rs::a_lit_picture_drawn_for_saving_is_the_sharpened_one`
- `crates/volsa-render/src/lit_picture.rs::a_lit_picture_drawn_a_few_at_a_time_is_the_one_drawn_all_at_once`
- `crates/volsa-render/src/lit_picture.rs::only_a_lit_scene_has_a_lit_picture_and_one_of_no_size_draws_nothing`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::a_lit_picture_of_no_size_or_too_large_is_refused_as_any_other`
- `crates/volsa-render/src/offscreen_scene/sharpen_tests.rs::a_lit_picture_with_nothing_uploaded_is_black`

### LT-15

A lit surface is drawn mostly in one pale tone, as a cast of it would be, and not in the grey the window makes of its own values, so that the light shows its shape where the scan is dark: a surface that even light draws dim is pale where the side light falls on it squarely, and the side away from the light is still the darker.

- `crates/volsa-render/src/offscreen_scene/tone_tests.rs::a_surface_that_is_dark_in_the_scan_is_drawn_pale_where_the_light_falls_on_it`
- `crates/volsa-render/src/offscreen_scene/tone_tests.rs::the_face_of_a_cut_keeps_the_scans_own_greys_in_either_light`
- `crates/volsa-render/src/offscreen_scene/tone_tests.rs::the_slice_drawn_in_the_scene_keeps_the_scans_own_greys_in_either_light`

## BL: open in a blink (design: 2026-12-02-volsa-open-in-a-blink-design.md)

### BL-01

The finished index does not depend on the order the files were read in: a series is described from the first of its files by name and lists its files as reading in name order would, whichever arrived first.

- `crates/volsa-dicom/src/index/first_tests.rs::the_most_detailed_series_is_read_first_and_named_once_it_is_whole`
- `crates/volsa-dicom/src/index/order_tests.rs::the_finished_index_does_not_depend_on_the_order_the_files_were_read_in`
- `crates/volsa-dicom/src/index/threads_tests.rs::an_index_read_on_several_threads_is_the_same_index`
- `docs/measurements/2026-12-02-open-in-a-blink.md`: Measurements: open in a blink

### BL-02

A report of progress names a series as read first only when the stretch of files it was sought in has been read whole, and only when that stretch is whole folders or holds the files of that one series and nothing else.

- `crates/volsa-dicom/src/index/first_tests.rs::the_most_detailed_series_is_read_first_and_named_once_it_is_whole`
- `crates/volsa-dicom/src/index/first_tests.rs::a_series_whose_files_do_not_lie_together_is_not_named`
- `crates/volsa-dicom/src/index/first_tests.rs::a_file_of_many_frames_found_by_a_scout_is_named_without_more_reading`
- `crates/volsa-dicom/src/index/threads_tests.rs::an_index_read_on_several_threads_is_the_same_index`

### BL-03

The files read to find the series to read first are bounded however large the export: 64 scouts at most (the first file of each folder, of the largest folders if there are more, and the rest spread evenly through folders of more than 512 files) and 24 more for each end of the stretch.

- `crates/volsa-dicom/src/index/first_tests.rs::few_files_are_read_before_the_series_read_first_however_large_the_export`

### BL-04

Every file is read once: a scout's header is kept and not read again, whether it lies in the stretch read first or not.

- `crates/volsa-dicom/src/index/first_tests.rs::every_file_is_read_once_scouts_and_all`

### BL-05

A source that cannot say its names, and an export of fewer than 64 files, are read in turn in name order as before, say their progress as before and name no series as read first.

- `crates/volsa-dicom/src/index/first_tests.rs::a_source_that_cannot_say_its_names_is_read_in_turn_and_names_no_series`
- `crates/volsa-dicom/src/index/first_tests.rs::a_small_export_is_read_in_turn_as_before`
- `crates/volsa-dicom/src/index/reading_tests.rs::indexing_by_headers_finds_and_reports_what_reading_whole_files_did`

### BL-06

A file that cannot be read ends the reading with its error, as before, whichever part of the reading meets it.

- `crates/volsa-dicom/src/index/first_tests.rs::a_file_that_cannot_be_read_ends_the_index_with_its_error`
- `crates/volsa-dicom/src/index/threads_tests.rs::a_file_that_cannot_be_read_stops_the_index_with_its_error`

### BL-07

The series read first can be decoded while the rest of the export is still being read: its files and no others, by their names, through a reader of its own.

- `crates/volsa-app/src/worker/early/tests.rs::the_series_read_first_can_be_read_before_the_export_is_read_through_and_no_other`
- `crates/volsa-app/src/worker/early/tests.rs::an_export_opened_on_disc_names_its_most_detailed_series_before_it_is_done`
- `crates/volsa-app/src/worker/early/tests.rs::a_file_of_the_series_read_first_can_be_read_at_every_moment_as_the_reading_ends`

### BL-08

A series read first is shown in the first viewport at once, at its middle slice, as the end of reading shows a series: only if that viewport is free, the series is the one that would be opened from what has been read so far, and an export is being read.

- `crates/volsa-app/src/reducer/opening_tests.rs::a_series_read_first_is_shown_at_once_at_its_middle_slice`
- `crates/volsa-app/src/reducer/opening_tests.rs::an_early_pick_is_opened_only_into_a_free_first_viewport`
- `crates/volsa-app/src/reducer/opening_tests.rs::an_early_pick_is_opened_only_if_the_end_of_reading_would_open_it`

### BL-09

Anything the person does to what is shown makes the early pick theirs: choosing a series, moving through slices, the view or the window of a viewport, the layout, pressing in a viewport, turning or cutting the 3D view, moving a plane, measuring, opening labels or a document, or starting work on the series.

- `crates/volsa-app/src/opening.rs::what_the_person_does_to_a_picture_is_a_touch_and_what_a_worker_reports_is_not`
- `crates/volsa-app/src/reducer/opening_tests.rs::a_touch_makes_the_early_pick_the_persons_and_it_stays`

### BL-10

When the export has been read through, an untouched early pick gives way to a more detailed series, or to the series shown last time when what is kept has been read, once; a touched one stays as the person has it and is never written as Volsa's own choice.

- `crates/volsa-app/src/reducer/opening_tests.rs::the_right_early_pick_stays_as_it_is_when_the_reading_ends`
- `crates/volsa-app/src/reducer/opening_tests.rs::a_series_chosen_by_hand_while_reading_is_still_built_again_at_the_end`
- `crates/volsa-app/src/reducer/opening_tests.rs::an_untouched_early_pick_gives_way_once_to_a_more_detailed_series`
- `crates/volsa-app/src/reducer/opening_tests.rs::an_untouched_early_pick_gives_way_to_the_series_shown_last_time`
- `crates/volsa-app/src/reducer/opening_tests.rs::a_touched_early_pick_does_not_give_way_to_the_series_shown_last_time`

### BL-11

Opening another export while the first is being read shows nothing of the first: the state is emptied, what a worker still says of the first (its index so far, that it is finished, that it failed, the series read first or let go of) is told by its number and changes nothing, and a worker gives nothing of an export that is no longer being read to be decoded.

- `crates/volsa-app/src/reducer/opening_tests.rs::opening_another_export_shows_nothing_of_the_first`
- `crates/volsa-app/src/reducer/opening_tests.rs::what_is_said_of_the_index_of_an_export_that_was_left_changes_nothing`
- `crates/volsa-app/src/worker/early/tests.rs::what_an_export_that_is_no_longer_being_read_names_is_not_made_readable`
- `crates/volsa-app/src/worker/early/tests.rs::what_is_said_of_an_exports_index_carries_the_number_of_that_export`

### BL-12

A series read first that a later report lists differently held more than was read: the workers let go of every slice and volume made of it at once, as if the export were opened afresh, and read no more of it until the reading ends; no viewport shows it from then, and the end of reading opens the most detailed series as it always did.

- `crates/volsa-app/src/reducer/opening_tests.rs::a_series_that_held_more_than_was_read_is_let_go_of_everywhere`
- `crates/volsa-app/src/reducer/opening_tests.rs::an_export_that_cannot_be_read_through_leaves_nothing_of_it_on_show`
- `crates/volsa-app/src/worker/early/tests.rs::a_report_that_lists_the_series_as_before_changes_nothing_and_names_nothing_again`
- `crates/volsa-app/src/worker/early/tests.rs::a_series_that_turns_out_to_hold_more_is_let_go_of_with_all_that_was_made_of_it`

### BL-13

From the moment something to open is chosen or dropped until the first of it has been read, the middle of the window says "Opening your scans.

- `crates/volsa-app/src/ui/welcome.rs::while_an_export_is_being_opened_the_middle_says_so_from_the_first_frame`

### BL-14

On the made-up disc of forty series in 8,000 files, laid out as a folder for each series, as one flat folder and as a compressed zip, the series shown early is the most detailed one and is the series shown when the disc has been read through.

- `crates/volsa-app/tests/phantom_disc.rs::the_most_detailed_series_of_the_disc_is_shown_early_and_stays_in_all_three_layouts`
- `crates/volsa-app/tests/phantom_disc.rs::the_whole_disc_is_forty_series_in_eight_thousand_files_one_plainly_the_most_detailed`
- `docs/measurements/2026-12-02-open-in-a-blink.md`: Measurements: open in a blink

### BL-15

Labels named when Volsa is started are opened on the series shown when the export has been read through, not on a series shown early.

- `crates/volsa-app/src/ui/labels/held_tests.rs::labels_that_wait_are_not_opened_on_a_series_shown_before_the_export_is_read_through`

## WP-F: the fit, for the wipe between two dates (design: 2026-12-03-volsa-wipe-design.md, part 3)

### WP-F1

The fit finds the turn and move a made-up pair was made with, within 1 mm at the worst corner of the first scan and within 1 degree: the same head on two dates, 256 x 256 x 200 voxels of 1 mm, the second turned a few degrees about each axis and moved 1 to 2 cm, with a bead more and noise and shading of its own.

- `crates/volsa-volume/src/fit/measure_tests.rs::measure_the_fit_at_full_size` (ignored: the gate does not run it)
- `crates/volsa-volume/src/fit/tests.rs::a_turn_and_a_move_between_two_dates_are_found`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F2

The same holds for a pair whose second scan's brightness is turned upside down, for thick slices (0.9 x 0.9 x 3 mm) against 1 mm cubes, and for two kinds of scan little alike.

- `crates/volsa-volume/src/fit/measure_tests.rs::measure_the_fit_at_full_size` (ignored: the gate does not run it)
- `crates/volsa-volume/src/fit/tests.rs::scans_whose_contrast_is_turned_upside_down_are_lined_up`
- `crates/volsa-volume/src/fit/tests.rs::thick_slices_are_lined_up_with_cubes`
- `crates/volsa-volume/src/fit/tests.rs::a_slab_is_lined_up_where_it_is`
- `crates/volsa-volume/src/fit/tests_held.rs::scans_of_two_kinds_little_alike_are_lined_up`

### WP-F3

Two scans already lined up are said to be: when they match and the best fit moves no corner of the first scan more than 4 mm for less than 0.02 in likeness, the outcome is `AsScanned`, nothing is moved (`to_use` gives no turn and no move) and `already_lined_up` says so.

- `crates/volsa-volume/src/fit/tests.rs::scans_already_lined_up_are_said_to_be_and_left_as_scanned`
- `crates/volsa-volume/src/fit/tests.rs::a_fit_that_hardly_moves_and_gains_nothing_finds_the_scans_lined_up_already`
- `crates/volsa-volume/src/fit/tests_held.rs::a_thin_slab_and_a_whole_head_of_one_sitting_stay_as_scanned`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F4

A fit is used only when it is clearly better: the second covers a tenth or more of the first (of its mask), the likeness (entropy correlation coefficient) is 0.08 or more, the fit stands out by 0.14 or more from fits 8 mm or 8 mm of turn away, and a fit that moves the scans gains 0.02 or more on them as scanned.

- `crates/volsa-volume/src/fit/tests.rs::a_head_against_shapes_it_is_not_is_not_lined_up`
- `crates/volsa-volume/src/fit/tests.rs::a_head_against_a_scan_of_one_value_is_not_lined_up`
- `crates/volsa-volume/src/fit/tests.rs::a_mask_off_the_first_grid_or_counting_nothing_is_refused`
- `crates/volsa-volume/src/fit/tests.rs::a_scan_too_coarse_or_not_read_whole_is_refused`
- `crates/volsa-volume/src/fit/tests.rs::a_fit_is_used_only_when_it_is_clearly_better_alike_peaked_and_covering`
- `crates/volsa-volume/src/fit/tests.rs::a_failed_or_given_up_fit_is_never_to_be_used`

### WP-F5

The search starts from several places and turns on the coarsest copies (as scanned, the middles together and the centres of brightness together, each with no turn and with 15 degrees either way about each axis), climbs each a little, climbs the best three to the end, climbs each of those on every size between the coarsest and the finest, and refines the one most alike on the last of them: a head turned 20 degrees about one axis and 12 about another is found within the budget.

- `crates/volsa-volume/src/fit/tests.rs::a_head_turned_far_is_found_from_a_turned_start`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F6

A mask on the first scan says how much each voxel counts, from 0 to 1, so that a fit can be made on the head alone; without one every voxel counts.

- `crates/volsa-volume/src/fit/tests.rs::a_mask_over_the_head_leaves_out_a_neck_bent_since`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F7

The same pair always gives the same fit: no random numbers, the pieces of each sum added in a fixed order, whatever the number of threads; a held volume gives the fit its values give.

- `crates/volsa-volume/src/fit/tests.rs::the_same_pair_gives_the_same_fit_on_any_number_of_threads`
- `crates/volsa-volume/src/fit/tests.rs::a_held_volume_is_fitted_as_its_values_are`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F8

The fit is bounded and can be given up: a fixed most of likenesses at each size and a fixed number of starts; asked to give up, it ends within 50 ms, and once told it stops at the next asking.

- `crates/volsa-core/src/held/tests.rs::a_slice_read_whole_holds_the_values_read_one_by_one`
- `crates/volsa-volume/src/fit/copies.rs::a_held_volume_gives_the_copy_its_values_give`
- `crates/volsa-volume/src/fit/copies.rs::a_copy_given_up_is_not_made_and_a_slice_not_there_is_said`
- `crates/volsa-volume/src/fit/measure_tests.rs::measure_giving_up_at_full_size` (ignored: the gate does not run it)
- `crates/volsa-volume/src/fit/search.rs::the_search_asks_no_more_than_it_is_given`
- `crates/volsa-volume/src/fit/search.rs::a_search_given_up_stops_at_once`
- `crates/volsa-volume/src/fit/tests.rs::a_fit_given_up_does_no_more_work_than_it_takes_to_hear_it`

### WP-F9

A fit says how far it can be trusted: sure, and kept rare (standing out by 0.3 or more, alike by 0.25 or more, covering half or more of the first scan), fair (used, but less than that), or none (not to be used); and how much it gained, and how much of the first scan it covers.

- `crates/volsa-volume/src/fit/tests.rs::a_fit_is_used_only_when_it_is_clearly_better_alike_peaked_and_covering`
- `crates/volsa-volume/src/fit/tests.rs::a_fit_that_hardly_moves_and_gains_nothing_finds_the_scans_lined_up_already`
- `crates/volsa-volume/src/fit/tests.rs::a_failed_or_given_up_fit_is_never_to_be_used`

### WP-F10

The search keeps to where the scans overlap: what it climbs is the likeness lowered in proportion where the second covers less than half of what it covers from the best start, and it looks at nothing turned more than 30 degrees, or moved more than half the shorter scan's longest side, from every start.

- `crates/volsa-volume/src/fit/tests_held.rs::the_likeness_the_search_climbs_falls_as_the_overlap_does`
- `crates/volsa-volume/src/fit/tests_held.rs::the_search_looks_no_farther_than_its_bounds_from_every_start`

### WP-F11

A brightness that slopes across each scan is evened out before the scans are compared: the mean difference of the logarithm of brightness between neighbouring voxels of the head within one tissue (differing by less than a tenth), along each axis, is divided out of each scan's copies, unless steeper than half the brightness in 100 mm.

- `crates/volsa-volume/src/fit/shading.rs::a_slope_of_brightness_is_divided_out`
- `crates/volsa-volume/src/fit/shading.rs::a_scan_of_one_value_or_with_too_little_head_is_left_as_it_is`

### WP-F12

Only the head counts: the head is found in each scan's finest copy (the brightness that parts its histogram best, the class its border is mostly not of, a band of 4 mm of air round it, holes filled, the largest piece kept) and only the first scan's head, within the mask where there is one, counts.

- `crates/volsa-volume/src/fit/head.rs::the_head_is_found_whole_and_the_air_left_out`
- `crates/volsa-volume/src/fit/head.rs::a_scan_of_noise_or_with_no_air_round_it_has_no_head_to_find`
- `crates/volsa-volume/src/fit/head.rs::holes_are_filled_and_only_the_largest_piece_is_kept`
- `crates/volsa-volume/src/fit/head.rs::the_head_is_found_where_the_air_is_bright_too`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F13

Two scans of different voxel sizes are compared as the coarser sees the head: along each axis, each copy is averaged over the length of the other's voxel there, in part at the ends, where that is a quarter longer than its own or more.

- `crates/volsa-volume/src/fit/thick.rs::a_fine_scan_is_averaged_across_a_stacks_thick_slices`
- `crates/volsa-volume/src/fit/thick.rs::a_fine_scan_is_averaged_over_a_coarser_scans_voxel_in_part_at_its_ends`
- `crates/volsa-volume/src/fit/thick.rs::nothing_is_averaged_against_a_scan_of_even_voxels_or_finer_ones`
- `crates/volsa-volume/src/fit/thick.rs::a_sagittal_stack_is_averaged_across_along_the_patients_x`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F14

Every pair of six looks of the made-up head (T1-, T2-, FLAIR-, PD- and diffusion-like, and pure noise standing for a phase map) on two visits, in four layouts of axial, coronal and sagittal stacks, thin and thick, with and without a slope of brightness, ends within 1 mm of the truth or refused; no fit used is wrong by more than 2 mm; the noise look is always refused.

- `crates/volsa-volume/src/fit/looks_tests.rs::measure_every_pair_of_looks` (ignored: the gate does not run it)
- `crates/volsa-volume/src/fit/looks_tests.rs::pairs_of_unlike_looks_are_lined_up_or_refused_and_noise_is_refused`

### WP-F15

The thresholds hold on scans as unclean as real heads, and on made-up fits near the thresholds: made-up pairs with tissue texture, a visit's blotches of brightness, softer edges and eight times the noise, whose true fits are 0.22 to 0.25 alike, are used and the head against unrelated shapes refused; fourteen made-up fits near the thresholds (likeness before and after, standout) are judged right or wrong as they are marked, and none of the right ones is sure.

- `crates/volsa-volume/src/fit/unclean_tests.rs::measure_the_unclean_pairs` (ignored: the gate does not run it)
- `crates/volsa-volume/src/fit/unclean_tests.rs::unclean_pairs_are_used_when_right_and_refused_when_unrelated`
- `crates/volsa-volume/src/fit/unclean_tests.rs::fits_near_the_thresholds_are_judged_right_or_wrong`
- `docs/measurements/2026-12-03-the-fit.md`: Measurements: the fit

### WP-F16

Two places that fit nearly as well are not chosen between: where another of the fits climbed to the finest copies, more than 16 mm from the one chosen (in the move and the turn at the corners), is 0.8 as alike or more, the fit is not used (`Failed`, no peak) and the scans are shown as scanned.

- `crates/volsa-volume/src/fit/tests.rs::a_fit_with_a_rival_far_from_it_nearly_as_alike_is_not_used`
- `docs/measurements/2026-12-03-the-fit-on-public-scans.md`: The fit on public scans of heads from several visits

## WP: the wipe between two dates (design: 2026-12-03-volsa-wipe-design.md, parts 1, 2 and 4)

### WP-01

The Frame of Reference of each series is kept only as a 64-bit digest; the identifier itself is never kept, logged or shown.

- `crates/volsa-core/src/frame.rs::the_digest_is_the_same_for_one_identifier_and_differs_for_another`
- `crates/volsa-core/src/frame.rs::the_digest_does_not_give_the_identifier_away`
- `crates/volsa-dicom/src/header/tests.rs::the_frame_of_reference_is_kept_as_a_digest_and_never_as_the_identifier`

### WP-02

Adding an export changes nothing shown: the views, the 3D view and the export's number stay as they were; its scans join the list while it is read, under their dates, and the export is listed as one export holding both would be.

- `crates/volsa-app/src/reducer/adding_tests.rs::adding_an_export_changes_nothing_shown_and_its_scans_join_the_list`
- `crates/volsa-app/src/reducer/adding_tests.rs::an_export_that_cannot_be_added_leaves_the_list_as_it_was_and_says_why`
- `crates/volsa-app/src/reducer/adding_tests.rs::adding_an_export_already_open_says_so_and_with_nothing_open_adding_opens`
- `crates/volsa-dicom/src/index/join_tests.rs::an_added_export_is_listed_as_one_export_of_both_would_be`
- `crates/volsa-dicom/src/index/join_tests.rs::a_study_in_both_holds_the_series_of_both_and_a_series_is_never_listed_twice`

### WP-03

A file of an added export is named with a prefix that begins with a character no file can be named with and says which export it is; the names of the first export do not change, and no two names collide; both exports' files are read from the one source.

- `crates/volsa-app/src/worker/adding_tests.rs::an_added_exports_files_are_named_apart_and_both_exports_are_read`
- `crates/volsa-dicom/src/source/joined/tests.rs::an_added_exports_files_are_named_apart_and_the_firsts_do_not_change`
- `crates/volsa-dicom/src/source/joined/tests.rs::a_join_of_a_join_reads_every_export_and_its_readers_do_too`
- `crates/volsa-dicom/src/source/joined/tests.rs::an_added_export_visits_the_files_it_is_asked_for_by_their_added_names`

### WP-04

Nothing is added while an export is being opened or added; what a worker says of an add once another export has been opened changes nothing, and nothing of it is joined.

- `crates/volsa-app/src/reducer/adding_tests.rs::what_is_said_of_an_add_after_another_export_is_opened_changes_nothing`
- `crates/volsa-app/src/reducer/adding_tests.rs::nothing_is_added_while_an_export_is_being_opened_or_added`
- `crates/volsa-app/src/worker/adding_tests.rs::opening_another_export_leaves_an_add_behind_and_nothing_of_it_is_read`
- `crates/volsa-app/src/worker/adding_tests.rs::an_export_that_cannot_be_added_says_why_and_the_open_one_is_read_as_before`

### WP-05

Left of the line the picture is the scan shown and right of it the scan compared, each to the pixel as it is drawn alone, wherever the line is; a scan compared with itself is the one picture; a scan placed elsewhere is read through the lining up at the same point of the patient.

- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::left_of_the_line_is_the_scan_shown_and_right_of_it_the_scan_compared_to_the_pixel`
- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::a_scan_compared_with_itself_is_the_one_picture_on_both_sides`
- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::a_scan_placed_elsewhere_is_read_through_the_lining_up_at_the_same_point_of_the_patient`

### WP-06

The card's ledger never answers that more fits than the card has; the scan compared gives way before the scan shown, for the scan shown or the labels, and the scan shown never gives way.

- `crates/volsa-render/src/ledger.rs::the_scan_compared_gives_way_before_the_scan_shown_and_the_scan_shown_never`
- `crates/volsa-render/src/ledger.rs::the_ledger_never_answers_that_more_fits_than_the_card_has`

### WP-07

The scan compared is built on the workers beside the scan shown, which is never given up; it is counted in the memory budget with it; it is halved until it fits one texture and the ledger's room, and one that no halving fits is refused with a sentence.

- `crates/volsa-app/src/volume_store/second.rs::the_scan_compared_is_kept_beside_the_scan_shown_and_counted_with_it`
- `crates/volsa-app/src/worker/second/tests.rs::the_scan_compared_is_built_beside_the_scan_shown_which_is_never_given_up`
- `crates/volsa-app/src/worker/second/tests.rs::a_scan_compared_too_large_for_the_room_left_is_halved_and_one_too_large_to_halve_is_refused`

### WP-08

Stopping the comparison, or showing another scan in its view, ends it and lets the scan compared go, on the processor and on the card; one let go of before it is built is not kept.

- `crates/volsa-app/src/reducer/compare_tests.rs::stopping_or_showing_another_scan_ends_the_comparison_and_lets_the_other_scan_go`
- `crates/volsa-app/src/worker/second/tests.rs::a_scan_compared_let_go_of_before_it_is_built_is_not_kept`
- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::left_of_the_line_is_the_scan_shown_and_right_of_it_the_scan_compared_to_the_pixel`

### WP-09

The scan compared is handed to the card in paced pieces of whole slices, never more than a frame's bytes (512 KiB), and only in frames the scan shown and the labels leave free.

- `crates/volsa-app/src/ui/compared.rs::the_scan_compared_goes_to_the_card_half_a_mebibyte_a_frame_at_most`
- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::the_scan_compared_is_handed_over_in_pieces_and_draws_the_same`
- `docs/measurements/2026-12-03-wipe.md`: Measurements: the wipe between two dates
- `docs/measurements/2026-12-03-wipe.md`: The long frames as comparing begins, again (10 December 2026)

### WP-10

The line is dragged by its grip and follows the pointer; a drag away from it is not its; Alt with an arrow moves it; the flick shows all of the scan shown, all of the scan compared, then half and half; it stays within the view.

- `crates/volsa-app/src/reducer/compare_tests.rs::the_line_is_moved_kept_in_the_view_and_flicked_from_one_scan_to_the_other`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::the_line_is_dragged_by_its_grip_and_follows_the_pointer`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::a_drag_away_from_the_line_is_not_the_lines`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::alt_with_an_arrow_moves_the_line_and_the_side_pointed_at_is_noted`

### WP-11

Each scan has its own window and its own colours; what is changed applies to the side last pointed at.

- `crates/volsa-app/src/reducer/compare_tests.rs::the_window_changed_is_that_of_the_side_last_pointed_at`
- `crates/volsa-render/src/offscreen_scene/compare_tests.rs::the_scan_compared_has_its_own_window_and_colours`

### WP-12

Each top corner names its scan and its date; the left says how the two were lined up, and that the files name two people where they do; the right says while the scan compared is read, at half detail, or why it cannot be compared.

- `crates/volsa-app/src/compare/tests.rs::the_view_says_how_the_two_were_lined_up_and_uses_the_fit_only_when_it_says_so`
- `crates/volsa-app/src/compare/tests.rs::two_scans_of_one_study_are_one_persons_and_no_frame_of_reference_is_no_sitting`
- `crates/volsa-app/src/reducer/compare_tests.rs::what_the_workers_say_of_the_scan_compared_is_kept_with_the_comparison`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::each_top_corner_names_its_scan_and_the_left_says_how_they_were_lined_up`

### WP-13

Comparing is greyed with a reason where the scan shown cannot be drawn whole from the card (a picture in colour, one volume of several, a scan held halved, another view chosen), where there is no other scan, and while an export is still being read; greyed, it does nothing.

- `crates/volsa-app/src/reducer/compare_tests.rs::comparing_is_greyed_with_a_reason_where_the_scan_shown_cannot_be_drawn_whole`
- `crates/volsa-app/src/reducer/compare_tests.rs::a_scan_is_not_compared_with_itself_nor_with_one_that_cannot_be`
- `crates/volsa-app/src/reducer/compare_tests.rs::nothing_is_compared_while_an_export_is_still_being_read`

### WP-14

Two scans of different sittings are lined up on a worker once the scan compared is ready, said with how far it has got, a twentieth at a time; the fit is given up when the comparison stops; the made-up pair is lined up within 1 mm and 1 degree, within 3 s.

- `crates/volsa-app/src/reducer/compare_fit_tests.rs::the_fit_is_switched_off_and_on_and_kept_while_the_export_is_open`
- `crates/volsa-app/src/reducer/compare_fit_tests.rs::two_scans_of_one_sitting_are_as_scanned_until_the_person_asks_for_the_fit`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_worker_lines_the_scans_kept_up_and_says_how_far_it_has_got`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_fit_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said`
- `crates/volsa-app/src/worker/fitting/tests.rs::measure_the_pair` (ignored: the gate does not run it)
- `docs/measurements/2026-12-03-wipe.md`: Measurements: the wipe between two dates

### WP-15

A fit is found once for each pair of dates (each a Frame of Reference) and used for every scan of the two dates, whatever its kind: diffusion, ADC, perfusion, phase, any plane (two anatomical scans shown are then fine-tuned from it: WP-21).

- `crates/volsa-app/src/compare/pairs.rs::anatomical_scans_are_lined_up_on_and_phase_diffusion_maps_and_perfusion_never`
- `crates/volsa-app/src/compare/tests.rs::a_fair_fit_and_one_found_on_other_scans_say_so`
- `crates/volsa-app/src/reducer/compare_fit_tests.rs::a_phase_scan_of_one_date_is_lined_up_with_the_other_by_the_fit_of_their_anatomical_scans`
- `crates/volsa-app/src/worker/fitting/tests.rs::the_pairs_are_tried_in_turn_on_scans_built_for_the_fit_alone_until_one_lines_up`

### WP-16

A fit that finds nothing to put right (it moves nothing, or does not better the scans as scanned) says "Already lined up as scanned", never that it could not line them up.

- `crates/volsa-app/src/compare/tests.rs::a_fair_fit_and_one_found_on_other_scans_say_so`
- `crates/volsa-app/src/reducer/compare_fit_tests.rs::nothing_to_put_right_is_already_lined_up_and_a_failure_is_tried_again_when_asked`
- `crates/volsa-app/src/reducer/compare_fit_tests.rs::two_dates_with_no_anatomical_scan_cannot_be_lined_up_and_say_so_at_once`

### WP-17

Nothing the window says of two scans compared speaks of a difference in the body: no "change", "grown", "new", "progress", "worse", "better" or the like.

- `crates/volsa-app/src/ui/help/wording_compare_tests.rs::the_check_catches_each_word_of_a_difference_and_lets_older_and_newer_through`
- `crates/volsa-app/src/ui/help/wording_compare_tests.rs::nothing_the_window_says_of_two_scans_speaks_of_a_difference_in_the_body`
- `crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`

### WP-18

No value of the scan compared is read as the scan shown's: right of the line the value under the pointer is the scan compared's, read in its own place through the lining up and its own placement, in its own unit, and says so; left of it, the scan shown's.

- `crates/volsa-app/src/session/away_value_tests.rs::the_scan_compared_put_away_is_read_by_a_worker_and_never_on_the_windows_thread`
- `crates/volsa-app/src/session/away_value_tests.rs::the_scan_shown_put_away_is_read_the_same_way`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::no_value_is_read_right_of_the_line`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::the_grip_is_whole_inside_the_view_wherever_the_line_is`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::the_window_numbers_are_those_of_the_scan_under_them`
- `crates/volsa-app/src/ui/viewport/wipe_tests.rs::right_of_the_line_the_value_is_the_scan_compareds_read_in_its_own_place`

### WP-19

Of the pairs of the two dates' anatomical scans, tried in turn, the first whose fit can be used is used, and the view says it is a fair match unless the fit itself is sure (WP-F9); no other pair is fitted to be compared with it.

- `crates/volsa-app/src/worker/fitting/choose.rs::the_first_fit_used_is_kept_sure_or_fair_as_the_fit_itself_says_whatever_another_finds`
- `crates/volsa-app/src/worker/fitting/choose.rs::one_fit_alone_is_fair_unless_sure_and_lined_up_as_scanned_is_already`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_fit_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said`
- `docs/measurements/2026-12-10-the-fit-on-whole-heads.md`: The fit on whole heads, against SimpleITK

### WP-20

While a view is drawn with both scans it compares, the measuring tools measure the scan shown, left of the line, as rulers and values are of the scan under the pointer: a press right of the line, with the mouse or Enter, begins nothing; a ruler, angle, marker or region with any part right of the line (the whole of a region's ellipse counts) is not added; both say "Only the scan left of the line is measured: nothing was added.

- `crates/volsa-app/src/ui/viewport/tools/sides.rs::what_is_measured_is_drawn_over_the_scan_shown_alone`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::a_ruler_left_of_the_line_is_measured_and_one_that_crosses_it_is_refused_with_a_sentence`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::a_press_right_of_the_line_begins_nothing_and_says_why`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::a_region_that_reaches_past_the_line_is_refused_and_one_left_of_it_is_measured`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::enter_right_of_the_line_places_nothing_and_left_of_it_places_the_point`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::with_the_line_at_the_right_edge_the_whole_picture_is_measured_as_before`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::a_region_whose_middle_and_corner_are_left_of_the_line_but_whose_edge_is_not_is_refused`
- `crates/volsa-app/src/ui/viewport/wipe_measure_tests.rs::while_the_scan_compared_is_not_drawn_the_whole_picture_is_the_scan_shown_and_measured`

### WP-21

Where the two scans compared are both anatomical (as WP-15 reads them) and the dates' fit, one to use (that turns and moves them, or finds nothing to put right), was found on other scans than these two, a worker fine-tunes the dates' fit on the two shown, starting from it, as WP-H10 fine-tunes.

- `crates/volsa-app/src/reducer/pair_tune_tests.rs::two_anatomical_scans_shown_are_fine_tuned_from_the_dates_fit_and_swapped_in_when_confirmed`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_refused_fine_tune_keeps_the_dates_fit_says_nothing_new_and_is_not_asked_again`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::only_two_anatomical_scans_other_than_the_pair_fitted_are_fine_tuned`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_fine_tune_from_another_fit_than_the_dates_changes_nothing_shown`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_lock_wins_over_a_fine_tune_of_the_pair_shown`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::two_dates_found_lined_up_already_are_fine_tuned_on_the_two_shown_from_as_scanned`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_fine_tune_given_up_when_the_comparison_stopped_is_asked_again_next_time`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::two_dates_locked_already_are_not_fine_tuned_on_the_two_shown`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_fine_tune_by_hand_of_two_anatomical_scans_searches_on_them_first`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_worker_fine_tunes_the_dates_fit_on_the_two_scans_shown_and_says_what_it_found`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_fine_tune_of_scans_that_cannot_be_read_says_nothing_so_it_is_asked_again_later`
- `docs/measurements/2026-12-10-the-fit-on-whole-heads.md`: The fit on whole heads, against SimpleITK

## WP-H: lining up by hand, fine-tuning and locking (design: 2026-12-03-volsa-hand-lineup-design.md)

### WP-H1

A fit hands back up to three places it found, the one chosen first and the others by likeness on the finest copies, best first; a place within 16 mm of a better one, or covering less than a tenth, is left out.

- `crates/volsa-app/src/worker/fitting/choose.rs::none_used_gives_the_guesses_of_the_first_pair_that_has_any`
- `crates/volsa-volume/src/fit/guesses/tests.rs::places_within_16_mm_of_a_better_one_are_left_out`
- `crates/volsa-volume/src/fit/guesses/tests.rs::a_used_fit_keeps_its_guesses_the_one_used_first`
- `crates/volsa-volume/src/fit/guesses/tests.rs::a_refused_fit_keeps_its_guesses_and_nothing_to_offer_has_none`
- `crates/volsa-volume/src/fit/guesses/tests.rs::fit_is_the_outcome_of_fit_guessing`

### WP-H2

Where Volsa's checks refuse its line-up and it has a guess, the view shows the best guess saying "Volsa's best guess, not confirmed: check it", written in amber, with "Guess 2 of 3" where there are several; Next guess steps through them, round again; the Line up switch shows the two as scanned in one action, and a guess is not fitted again.

- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests/keys.rs::the_best_guess_is_written_in_amber_and_nothing_else_is`

### WP-H3

A left drag in a view lined up by hand moves the scan compared as far, in the patient, as the pointer moved on the screen at the view's own scale, in the view's plane, at any zoom and whatever the view's mirroring, quarter turns or convention.

- `crates/volsa-app/src/compare/by_hand/tests.rs::a_move_carries_the_scan_compared_along_with_it`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_drag_moves_the_scan_as_far_as_the_pointer_at_any_zoom`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_drag_follows_the_pointer_in_a_mirrored_and_turned_view`
- `crates/volsa-app/src/ui/viewport/by_hand_tests.rs::the_axes_of_a_view_point_as_its_picture_does`
- `crates/volsa-app/src/ui/viewport/by_hand_tests.rs::a_mirrored_view_turns_its_axes_as_its_picture_is_turned`

### WP-H4

Shift with a left drag turns the scan compared about the axis out of the screen and the patient point under where the drag began, anticlockwise as seen for a pointer going anticlockwise; the turn waits until the pointer, the pointer before it and the way between them are 8 points or more from where the drag began.

- `crates/volsa-app/src/compare/by_hand/tests.rs::a_turn_carries_it_round_the_point_about_the_axis`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_shift_drag_turns_the_scan_about_where_the_drag_began_about_the_axis_out_of_the_screen`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_turn_waits_until_the_pointer_is_clear_of_where_the_drag_began`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_shift_drag_that_passes_over_where_it_began_in_one_frame_turns_nothing_for_it`
- `crates/volsa-volume/src/fit/rigid.rs::a_turn_read_back_from_its_map_sends_every_point_where_the_map_does`
- `crates/volsa-volume/src/fit/rigid.rs::a_map_that_stretches_or_mirrors_is_not_a_turn`
- `crates/volsa-volume/src/fit/rigid.rs::the_inverse_undoes_the_turn_and_the_move`

### WP-H5

In the view lined up by hand, the arrows move the scan 1 mm in the view's plane (5 mm with Shift; Alt with an arrow stays the line's), Enter locks, Ctrl+Z takes back and Esc cancels (with the pointer over the view and no measuring tool in hand, as Cancel's hint says); Q and E turn it 1 degree (5 with Shift) about the middle of the slice shown, however the view is zoomed and moved, A and Z move it 1 mm through the slices (5 with Shift).

- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::q_e_a_and_z_turn_and_move_the_scan_and_five_times_as_far_with_shift`
- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::the_hints_of_cancel_and_lock_say_when_what_they_promise_holds`
- `crates/volsa-app/src/ui/commands/tests.rs::no_two_commands_share_a_key`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::the_view_leaves_enter_and_the_arrows_to_a_button_that_has_the_keyboard`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::ctrl_z_while_volsa_fine_tunes_takes_nothing_back_of_the_measurements`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests/keys.rs::the_arrows_move_the_scan_a_millimetre_and_five_with_shift_and_alt_arrows_stay_the_lines`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests/keys.rs::enter_locks_ctrl_z_takes_back_and_escape_cancels_while_lining_up_by_hand`
- `crates/volsa-app/src/ui/viewport/by_hand_tests.rs::the_keys_turn_about_the_middle_of_the_slice_however_the_view_is_zoomed_and_moved`

### WP-H6

Lining up by hand begins from what is shown (Volsa's line-up, the guess shown, or the two as scanned) and turns the switch on; Cancel puts the placement and the switch back exactly; Undo steps back one drag or key at a time, the last 100 kept; a step asks nothing of the workers.

- `crates/volsa-app/src/reducer/hand_tests.rs::adjusting_starts_from_what_is_shown`
- `crates/volsa-app/src/reducer/hand_tests.rs::a_step_moves_the_scan_and_asks_nothing_of_the_workers`
- `crates/volsa-app/src/reducer/hand_tests.rs::undo_steps_back_one_drag_at_a_time`
- `crates/volsa-app/src/reducer/hand_tests.rs::cancel_puts_the_placement_and_the_switch_back_exactly`
- `crates/volsa-app/src/reducer/hand_tests.rs::the_steps_of_a_go_are_bounded`
- `crates/volsa-app/src/reducer/hand_tests.rs::the_switch_and_a_second_begin_do_nothing_while_adjusting`
- `crates/volsa-app/src/reducer/hand_tests.rs::stopping_the_comparison_drops_the_go`
- `crates/volsa-app/src/reducer/hand_tests.rs::two_scans_of_one_sitting_are_not_lined_up_by_hand_and_say_why`

### WP-H7

A lock is for the two dates: every scan of one is placed by it against every scan of the other, in every view comparing them, and either way round (turned back); nothing moves it, and a late fit of Volsa's leaves it shown; Unlock adjusts from it, and Cancel then leaves it locked as it was.

- `crates/volsa-app/src/reducer/lock_tests.rs::locking_keeps_the_line_up_for_every_scan_of_the_two_dates_and_asks_for_it_to_be_kept`
- `crates/volsa-app/src/reducer/lock_tests.rs::a_lock_wins_over_volsa_and_nothing_moves_it`
- `crates/volsa-app/src/reducer/lock_tests.rs::the_switch_shows_a_locked_pair_as_scanned_and_back`
- `crates/volsa-app/src/reducer/lock_tests.rs::unlock_adjusts_from_the_lock_and_cancel_leaves_it_locked_as_it_was`
- `crates/volsa-app/src/reducer/lock_tests.rs::a_lock_holds_when_the_two_dates_are_compared_the_other_way_round`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_lock_wins_over_a_fine_tune_of_the_pair_shown`
- `crates/volsa-app/src/reducer/pair_tune_tests.rs::two_dates_locked_already_are_not_fine_tuned_on_the_two_shown`

### WP-H8

The hand line-up wins over Volsa's while it exists; Forget gives Volsa's own back (asking for it where none is kept) and forgets the lock here and on this computer.

- `crates/volsa-app/src/reducer/lock_tests.rs::a_lock_wins_over_volsa_and_nothing_moves_it`
- `crates/volsa-app/src/reducer/lock_tests.rs::forget_gives_volsas_line_up_back_and_forgets_the_lock`

### WP-H9

A lock of two dates with Frames of Reference is kept on this computer in `places.json`, under the two 64-bit digests (never the identifiers), as six numbers and who lined it up; read back with an export's places, it shows the two locked as they were; at most 500 are kept, the oldest dropped first; a lock that does not read as one (a number that is not one, a turn past half a turn, a move past 1000 mm, an unknown who, a key that is not two digests) is left out and the file's places kept, and one the file would not give back so is never written: an older lock kept for the two dates is forgotten in its place.

- `crates/volsa-app/src/places/kept/tests.rs::a_lock_is_kept_under_the_two_frames_read_back_and_forgotten`
- `crates/volsa-app/src/places/kept/tests.rs::a_lock_holds_six_numbers_and_who_and_nothing_from_the_files`
- `crates/volsa-app/src/places/kept/tests.rs::a_lock_that_is_not_numbers_is_never_written`
- `crates/volsa-app/src/places/kept/tests.rs::at_most_500_locks_are_kept_the_oldest_dropped_first`
- `crates/volsa-app/src/places/kept/tests.rs::a_file_without_locks_or_with_a_lock_changed_by_hand_keeps_its_places`
- `crates/volsa-app/src/places/kept/tests.rs::locks_written_as_nothing_or_as_a_list_keep_the_places_and_hold_no_lock`
- `crates/volsa-app/src/places/kept/tests.rs::a_number_past_what_can_be_read_drops_its_entry_alone`
- `crates/volsa-app/src/reducer/lock_tests.rs::dates_with_no_frame_of_reference_are_locked_while_the_export_is_open_only`
- `crates/volsa-app/src/reducer/lock_tests.rs::a_lock_read_from_this_computer_shows_the_two_dates_locked_as_they_were`
- `crates/volsa-app/src/reducer/lock_tests.rs::a_lock_made_in_this_run_is_not_replaced_by_what_the_file_held`
- `crates/volsa-app/src/worker/places/tests.rs::a_lock_kept_is_read_back_with_the_places`
- `crates/volsa-app/src/worker/places/tests.rs::a_lock_that_would_not_be_read_back_is_not_written_and_forgets_the_one_before`
- `crates/volsa-app/src/worker/places/tests.rs::places_asked_for_while_a_write_is_under_way_wait_on_no_worker_and_come_once_it_lands`
- `crates/volsa-core/src/frame.rs::the_digest_is_read_back_as_it_was_kept`

### WP-H10

Fine-tune searches from the person's placement alone, within 10 degrees about each axis and 15 mm, coarse to fine; it is confirmed only when it passes the fit's floors of cover, likeness and standout, stays within its bounds, and is at least as alike as the person's placement on the finest copies; a placement right already is confirmed, not refused; shapes that are not a head are not confirmed from any start.

- `crates/volsa-volume/src/fit/near/tests.rs::a_rough_placement_by_hand_is_fine_tuned_to_the_truth`
- `crates/volsa-volume/src/fit/near/tests.rs::a_placement_right_already_is_confirmed_not_refused`
- `crates/volsa-volume/src/fit/near/tests.rs::fine_tuning_stays_within_its_bounds_of_the_start`
- `crates/volsa-volume/src/fit/near/tests.rs::shapes_that_are_not_a_head_are_not_confirmed_from_any_start`
- `crates/volsa-volume/src/fit/near/tests.rs::a_fine_tune_is_judged_by_the_floors_the_bounds_and_the_persons_placement`
- `crates/volsa-volume/src/fit/near/tests.rs::a_fine_tune_given_up_does_no_more_work_than_it_takes_to_hear_it`
- `crates/volsa-volume/src/fit/near/tests.rs::measure_fine_tuning_at_full_size` (ignored: the gate does not run it)

### WP-H11

Fine-tune runs on a worker on the same anatomical pairs as Volsa's line-up, from the person's placement (the two scans shown first, where both are anatomical, as WP-21 fine-tunes them), the first pair confirmed used and a fair match unless the fine-tune itself is sure; a confirmed one moves the scan and says "Lined up by hand, fine-tuned by Volsa"; a refused one leaves the person's placement and says "Volsa could not confirm this: lined up by hand"; while it runs nothing is stepped, taken back or fine-tuned again; its answer after Cancel, after the comparison stopped, for other dates, or for a go begun since from another placement changes nothing; dates with no anatomical pair cannot be fine-tuned and say why.

- `crates/volsa-app/src/reducer/pair_tune_tests.rs::a_fine_tune_by_hand_of_two_anatomical_scans_searches_on_them_first`
- `crates/volsa-app/src/reducer/tune_tests.rs::an_answer_for_a_go_cancelled_is_not_taken_by_the_next`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_worker_fine_tunes_from_the_placement_given_and_says_what_it_found`
- `crates/volsa-app/src/worker/fitting/tests.rs::a_fine_tune_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said`

### WP-H12

The view always says who lined the two up: "Lining up by hand: drag to move, Shift+drag to turn" while adjusting; locked, "Lined up by hand", "Lined up by hand, fine-tuned by Volsa" (with the fair note), "Volsa's best guess, locked by you" or "Lined up by Volsa, locked by you"; with the switch off, as scanned.

- `crates/volsa-app/src/compare/tests.rs::a_line_up_by_hand_says_who_lined_it_up_while_the_switch_is_on`
- `crates/volsa-app/src/reducer/lock_tests.rs::who_is_said_as_it_was_locked`
- `crates/volsa-app/src/ui/help/wording_compare_tests.rs::nothing_the_window_says_of_two_scans_speaks_of_a_difference_in_the_body`

### WP-H13

Nothing of lining up by hand runs on the window's thread beyond the six numbers: a drag or a key changes the placement in the reducer, which reaches the card through the uniform the plane shader reads; nothing is resampled on the processor.

- `crates/volsa-app/src/reducer/hand_tests.rs::a_step_moves_the_scan_and_asks_nothing_of_the_workers`
- `docs/measurements/2026-12-03-hand-lineup.md`: Measurements: lining up by hand and fine-tuning

### WP-H14

Every button and key is an entry of the list of actions, greyed with a reason ending in a full stop when it cannot be used, found by its words ("line up", "align", "adjust", "by hand", "move"); the View tab offers what fits what the view is doing; the compared scan's card menu offers Line up by hand, or Unlock once locked; the Line up switch is greyed while lining up by hand.

- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::every_button_and_key_of_lining_up_by_hand_is_an_entry_greyed_with_a_reason_when_not_comparing`
- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::line_up_by_hand_is_found_by_its_words`
- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::the_switch_is_greyed_while_lining_up_by_hand`
- `crates/volsa-app/src/ui/commands/by_hand_tests.rs::the_hints_of_cancel_and_lock_say_when_what_they_promise_holds`
- `crates/volsa-app/src/ui/rail/card_compare_tests.rs::the_scan_compareds_menu_offers_line_up_by_hand_and_unlock_once_locked`
- `crates/volsa-app/src/ui/search/tests.rs::every_command_is_found_by_its_name_and_each_of_its_words`
- `crates/volsa-app/src/ui/tabs/view/compare_tests.rs::the_compare_section_offers_what_fits_what_the_view_is_doing`

### WP-H15

While lining up by hand, the tool in hand draws nothing and the left drag is the line-up's; a drag on the line's grip still moves the line; right and middle drags and the wheel do what they did; nothing is dragged while Volsa fine-tunes; a locked line-up shows a padlock that unlocks it.

- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::a_drag_on_the_lines_grip_moves_the_line_and_not_the_scan`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::right_and_middle_drags_and_the_wheel_are_left_as_they_were`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests.rs::with_a_ruler_in_hand_a_drag_while_lining_up_by_hand_moves_the_scan_and_draws_nothing`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests/keys.rs::nothing_is_dragged_while_volsa_fine_tunes`
- `crates/volsa-app/src/ui/viewport/by_hand_drag_tests/keys.rs::a_locked_line_up_shows_a_padlock_that_unlocks_it`

## Not shown by a test, recorded check or measurement

- SF-05
- SW-05
- PL-22
- VN-04
- ST-11
