libfastrand.rlib: functional/lib.rs
	rustc --crate-name fastrand --crate-type lib --edition 2021 $<

runf1:
	rustc --edition 2024 -D warnings -C opt-level=3 functional/main.rs 
	./main
	rm ./main

runf2: libfastrand.rlib
	rustc --edition 2024 -D warnings -C opt-level=3 functional/main1.rs --extern fastrand=libfastrand.rlib -o main1
	./main1
	rm ./main1

runt:
	rustc --edition 2024 -D warnings -C opt-level=3 text_normalizer/main1.rs
	head -n 200 ./text_normalizer/kjv.txt | ./main1
	rm ./main1
