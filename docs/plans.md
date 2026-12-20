2026-12-12 ギア5速：テストもコードもAIが書く。人間は仕様書やADRを作成するだけで、コードレビューはしない

# #443 Flip objects left to right and top to bottom

## core (tests/it/flipping.rs)
- [ ] new_objects_are_not_flipped
- [ ] flip_toggles_only_on_the_selected_object
- [ ] flipping_keeps_the_frame_and_the_rotation
- [ ] flipping_is_an_unsaved_change
- [ ] duplicate_has_the_flip_of_the_original
- [ ] flip_is_saved_in_the_manifest
- [ ] saved_flip_is_read_back_as_it_was
- [ ] file_without_flip_or_with_null_is_read_as_not_flipped
- [ ] file_with_a_flip_that_is_not_a_bool_is_refused

## ui (tests/it/flipped_objects.rs)
- [ ] flip_toggles_sit_at_the_right_end_of_the_size_block_in_two_rows
- [ ] flip_toggles_are_disabled_without_a_selection_and_show_the_flip_of_the_selected_object
- [ ] pressing_the_flip_toggles_mirrors_the_picture_on_the_sheet
- [ ] flipped_text_is_drawn_mirrored_in_its_frame
- [ ] flipped_and_turned_picture_is_mirrored_before_it_turns
- [ ] flipped_objects_are_mirrored_in_the_exported_png
