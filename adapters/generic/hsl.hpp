// Pembungkus RAII C++17 di atas C ABI (dasar untuk Unreal, GDExtension, atau engine C++ lain). Terkompilasi dan diuji di Linux oleh examples/c/main.cpp.
#pragma once
#include <stdexcept>
#include <string>
#include "hsl.h"

namespace hsl {
class Simulation {
public:
    explicit Simulation(const std::string &save_root = "saves") : h_(hsl_create(save_root.c_str())) {
        if (!h_) throw std::runtime_error("hsl_create gagal");
    }
    ~Simulation() { hsl_destroy(h_); }
    Simulation(const Simulation &) = delete;
    Simulation &operator=(const Simulation &) = delete;
    std::string call(const std::string &request) {
        char *raw = hsl_call(h_, request.c_str());
        std::string out = raw ? raw : "";
        hsl_free_string(raw);
        return out;
    }
private:
    HslHandle *h_;
};
}  // namespace hsl
