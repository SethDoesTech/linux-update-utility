## Documentation for Linux Update Utility

Linux Update Utility is a Qt6, Rust and Bash GUI for easily
updating a Linux system with a desktop. 

`main.rs` is the GUI logic. It starts Qt, loads the graphical interface and handles button prompts.

Updates run a seperate thread to keep things responsive,
it would seem thats also just the natural way to run
a program like this.

`Main.qml` handles the layout. Window, buttons, layout,
terminal output display and it communitcate with the Rust
backend to handle user interactions.

`terminal.rs` is a program for executing the update script, capturing the output and reporting the status
of the script during its execution.

`scripts/Update.sh` is pretty self explanatory. It's the
script the update button actually runs, it updates your
system.

`scripts/sysinfo.sh` is a simply script for gathering
information about your computer to be displayed in a 
system information menu. 

Update process
When the user clicks Update System:
1. Main.qml calls the Rust backend's update() function.
2. main.rs sets `running` to true and starts a background thread. The window replaces the update button with a spinner and “Running updates...” while the backend blocks duplicate runs.
3. terminal.rs executes update.sh using Bash.
4. The window receives script output line by line. You can show or hide the terminal during the update.
5. When the script finishes, main.rs clears `running` and emits `updateFinished(success)`. The window restores the update button and opens a dialog showing whether the script succeeded or failed.
