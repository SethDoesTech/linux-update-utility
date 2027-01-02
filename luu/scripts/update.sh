#!/bin/bash

echo "This is a place holder for the update script."

i=10
while [ "$i" -gt 0 ]; do
  printf '\r%2d seconds remaining' "$i"
  sleep 1
  i=$((i - 1))
done
printf '\rTime is up!       \n'