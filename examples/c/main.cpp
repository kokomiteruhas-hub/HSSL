#include <iostream>
#include "hsl.hpp"
int main() {
    hsl::Simulation sim("saves-cpp");
    std::cout << sim.call(R"({"op":"create","seed":1,"config":{"population":10}})") << "\n";
    std::cout << sim.call(R"({"op":"step","hours":24})") << "\n";
}
