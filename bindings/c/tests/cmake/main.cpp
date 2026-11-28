// ZumenConfig.cmake 経由で zumen.hpp をリンクして呼ぶ最小の C++17 テスト

#include <iostream>
#include <string>
#include <string_view>

#include "zumen.hpp"

int main() {
    try {
        zumen::Session session = zumen::Session::open();
        const std::string_view dxf =
            "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n10\n21\n5\n0\nENDSEC\n0\nEOF\n";
        session.push("line.dxf", dxf);

        zumen::Bytes opened = session.call(R"({"v":1,"op":"open","input":"line.dxf"})");
        std::string_view opened_view = opened.text();
        std::size_t key = opened_view.find(R"("doc":")");
        if (key == std::string_view::npos) {
            std::cerr << "open response missing doc\n";
            return 1;
        }
        std::size_t start = key + 7;
        std::size_t end = opened_view.find('"', start);
        if (end == std::string_view::npos) {
            std::cerr << "open response malformed doc\n";
            return 2;
        }
        std::string doc(opened_view.substr(start, end - start));

        std::string req = R"({"v":1,"op":"scene","doc":")" + doc + R"(","from":"space/0"})";
        session.call(req);
        zumen::Bytes blob = session.take(0);
        zumen::Scene scene = zumen::Scene::read(blob);
        zumen::Column<float> xy = scene.column<float>(ZM_SCENE_SECTION_LINE_XY);
        if (xy.rows() != 2) {
            std::cerr << "unexpected line_xy rows: " << xy.rows() << "\n";
            return 3;
        }
        return 0;
    } catch (const std::exception &error) {
        std::cerr << error.what() << "\n";
        return 4;
    }
}
