<!-- markdownlint-disable MD007 MD010 -->
# BrimKit Roadmap

## 0. Pre-released

### 0.1. Desktop Foundation

- [x] 0.1pr1 Analyse the original BrimKit (code and actual UI)
- [x] 0.1pr2 Setup Rust (with `macroquad`)
- [x] 0.1pr3 Set up basic app state and screen router (Home, Metronome, Tuner,
Record, Notes, Score)
- [x] 0.1pr4 Build UI features (buttons)

### 0.2. Core Audio and Maths

- [x] 0.2pr1 Make `play` with freq or note, time (ms or s) and instrument
- [ ] 0.2pr2 Make `audio_to_pitch`

### 0.3. Feature Vertical Slices

- [ ] 0.3pr1 Metronome
	- [ ] Drifting-free beak scheduler using `Instant`
	- [ ] Visualise something for the metronome
	- [ ] Mutli-track BPM list with add, remove and mut toggles
- [ ] 0.3pr2 Tuner
	- [ ] Listen to microphone and feed it to audio_to_pitch
	- [ ] Frequency to MIDI note name + cents offset maths (and non-A4 = 440Hz)
	- [ ] Smooth visual needle / cents bar
- [ ] 0.3pr3 Home and Practice Timer
	- [ ] Elapsed practice stopwatch + countdown timer with alarm beep
	- [ ] Save/load practice log locally (`.txt` or `.log`)
- [ ] 0.3pr4 Notes and Score
	- [ ] Basic storing notes
	- [ ] Simple staff renderer and playback using `play`

### 0.4. Mobile Readiness and Android Packaging

- [ ] 0.4pr1 Add touch input support and scale hitboxes for mobile screens
- [ ] 0.4pr2 Test Android build pipeline
- [ ] 0.4pr3 Run and verify the compiled `.apk` on either AVD or on phone
- [ ] 0.4pr4 Verify microphone permissions and audio latency on Android

## 1. After release

### 1.1 Add web support

- [ ] Compile for WASM and write the frontend for it
