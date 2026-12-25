# Web MQTT Chess
This is just an exercise to create a visualization running a simple WASM application in a Web browser for the [Chess WASM](https://github.com/gnietof/chess-wasm/) project.
Chess WASM plays a chess game (using the Stockfish engine) and publishes each move in a MQTT topic. Web MQTT Chess subscribes to that topic and updates dynamically the game on screen.

## Running
This application runs in a web browser. So running an HTTP server which provides the binary file is required. 
The easiest way is just running this Python command while in the directory where the project is stored.
```
python3 -m http.server 8080
``` 
And then pointing the browser to http://localhost:8080.  
<img width="500" height="551" alt="image" src="https://github.com/user-attachments/assets/6cfb06b2-c820-46ab-a11e-c9654076819e" />

## Examples
Initial position before the game starts. In fact, this position is never being displayed as the first board status published by Chess WASM is after the first move.  
<img width="492" height="493" alt="image" src="https://github.com/user-attachments/assets/6be78022-e686-4e7a-90ff-77be7eda9dc2" />

This is a WIN. Whites gave checkmate. Whites were playing at 3100 ELO and blacks at 1320 ELO.  
<img width="490" height="490" alt="image" src="https://github.com/user-attachments/assets/e1b9e360-2fe2-4276-9ab8-d7af0f5755f2" />

This is a DRAW with whites playing at 3100 ELO and blacks at 3000 ELO.  
<img width="489" height="490" alt="image" src="https://github.com/user-attachments/assets/1cedc363-af33-432d-9a36-4f6429e309f9" />

This game ended in a DRAW because of 'insufficient material'. Both players were playing at 3100 ELO.  
<img width="490" height="491" alt="image" src="https://github.com/user-attachments/assets/f9baee5b-12ca-49eb-9f8a-3e628cc2978e" />

And this one is a DRAW because of a stalemate. Both players were playing at 3100 ELO.  
<img width="491" height="492" alt="Screenshot 2026-12-23 201428" src="https://github.com/user-attachments/assets/0929b9b9-4cf8-429c-bab1-ff3eefd179c1" />
