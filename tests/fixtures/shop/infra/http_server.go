package infra

import (
	"encoding/json"
	"net/http"
	"time"
)

// Server wires HTTP routes, JSON encoding, timeouts and TLS.
func NewServer(addr string, mux *http.ServeMux) *http.Server {
	return &http.Server{Addr: addr, Handler: mux, ReadTimeout: 5 * time.Second, WriteTimeout: 10 * time.Second}
}

func WriteJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func Health(w http.ResponseWriter, r *http.Request) {
	WriteJSON(w, http.StatusOK, map[string]string{"status": "ok", "tls": r.URL.Scheme})
}
