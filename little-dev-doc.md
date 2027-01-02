I use this flag combination when I compile:

cargo build --release --offline

Also a reminder for me on ram limited systems that you can
use -j(X) (x = an arbitrary number) to limit the number of 
concurrent compilation jobs. 

Get tools:

sudo pacman -S --needed base-devel rust qt6-base qt6-declarative qt6-wayland qt6-tools clang lld cmake

Failure cases in the script completion dialog
were verified by setting `exit 1` at the end
of the script. 