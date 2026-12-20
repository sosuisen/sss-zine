2026-12-12 ギア5速：テストもコードもAIが書く。人間は仕様書やADRを作成するだけで、コードレビューはしない

# #444 Reset an image to its original size

## core (tests/it/original_size.rs)
- [ ] original_size_gives_the_pixel_size_to_a_resized_image
- [ ] original_size_keeps_the_top_left_corner_the_rotation_and_the_flip
- [ ] original_size_of_an_image_at_its_pixel_size_is_not_an_unsaved_change
- [ ] original_size_of_an_image_fitted_to_the_sheet_is_its_pixel_size

## ui (tests/it/original_size.rs)
- [ ] original_size_button_sits_between_keep_ratio_and_the_vertical_flip
- [ ] original_size_button_is_enabled_only_for_a_selected_image
- [ ] pressing_original_size_shows_the_pixel_size_and_keeps_the_angle_and_flip
