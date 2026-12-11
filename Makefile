runf:
	rustc --edition 2024 -D warnings -C opt-level=3 functional/main.rs
	./main
	rm ./main

runt:
	rustc --edition 2024 -D warnings -C opt-level=3 text_normalizer/main1.rs
	head -n 200 ./text_normalizer/kjv.txt | ./main1
	rm ./main1
