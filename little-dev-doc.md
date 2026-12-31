I use this flag combination when I compile:

cargo build --release --offline

Also a reminder for me on ram limited systems that you can
use -j(X) (x = an arbitrary number) to limit the number of 
concurrent compilation jobs. 