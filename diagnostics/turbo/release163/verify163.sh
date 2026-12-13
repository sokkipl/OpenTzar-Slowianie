#!/bin/bash
set -eu
./"$1" 'gameplay::ai::build::tests::' 'gameplay::ai::defence::tests::' 'gameplay::ai::navy::tests::' 'gameplay::tests::player_gameplay_fish' 'gameplay::ai::harvest::tests::' 'gameplay::movement_tests::' 'turbo_fish_overlap' 'turbo_target_prefilter' 'gameplay::combat::tests::' 'gameplay::combat_tests::' 'gameplay::ai::war::tests::' --include-ignored --test-threads=1
