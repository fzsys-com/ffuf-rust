// Recursion support (stub — to be implemented in Phase 2)
// 
// ffuf recursion: when a match is found, the URL path is extended
// with the matched value and the fuzzing continues on the new path.
// 
// Example:
//   ffuf -w wordlist.txt -u https://target/FUZZ -recursion -recursion-depth 2
//
// This is implemented in Phase 2 after the core fuzzer is stable.
