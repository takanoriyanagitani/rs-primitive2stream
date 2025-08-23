#!/bin/sh

dd \
	if=/dev/urandom \
	of=/dev/null \
	bs=1048576 \
	count=32 \
	status=progress

dd \
	if=/dev/urandom \
	of=/dev/stdout \
	bs=1048576 \
	count=32 \
	status=none |
	./primitive2stream |
	dd \
		if=/dev/stdin \
		of=/dev/null \
		bs=1048576 \
		status=progress
