// SPDX-License-Identifier: BSL-1.0 AND GPL-2.0-or-later
// Übersetzt aus Boost.Geometry / OpenSoar
// drv_rtree.cpp

#include "Geo/Flat/BoostFlatBoundingBox.hpp"
#include <boost/geometry/geometry.hpp>
#include <boost/geometry/index/rtree.hpp>
#include <boost/geometry/index/predicates.hpp>
#include <boost/geometry/index/detail/rtree/utilities/statistics.hpp>
#include <iostream>
#include <string>
#include <vector>
#include <sstream>
#include <tuple>
#include <algorithm>
#include <utility>

struct Item {
    int id;
    FlatBoundingBox box;
    bool operator==(const Item& o) const {
        return id == o.id && 
               box.lower_left.x == o.box.lower_left.x && box.lower_left.y == o.box.lower_left.y &&
               box.upper_right.x == o.box.upper_right.x && box.upper_right.y == o.box.upper_right.y;
    }
};

namespace boost::geometry::index {
    template <>
    struct indexable<Item> {
        using result_type = FlatBoundingBox;
        result_type operator()(Item const& item) const {
            return item.box;
        }
    };
}

using Tree = boost::geometry::index::rtree<Item, boost::geometry::index::rstar<16>>;

// Hoehe = leafs_level + 1 (utilities/view.hpp:50 -> rtree.hpp:1641 depth() liefert m_members.leafs_level). Die Boost-eigene
// statistics()-Zaehlung "levels" ist fehlerhaft (zaehlt Ebenen unter der Wurzel nicht), daher nicht benutzt.
static size_t get_tree_height(Tree const& tree) {
    boost::geometry::index::detail::rtree::utilities::view<Tree> v(tree);
    return v.depth() + 1;
}

namespace bgi = boost::geometry::index;

int main() {
    Tree rtree;
    std::string line;
    while (std::getline(std::cin, line)) {
        std::istringstream iss(line);
        std::string cmd;
        if (!(iss >> cmd)) continue;

        if (cmd == "insert") {
            int id, x1, y1, x2, y2;
            iss >> id >> x1 >> y1 >> x2 >> y2;
            Item item{id, FlatBoundingBox(FlatGeoPoint(x1, y1), FlatGeoPoint(x2, y2))};
            rtree.insert(item);
            std::cout << "size " << rtree.size() << "\n";
        } else if (cmd == "remove") {
            int id, x1, y1, x2, y2;
            iss >> id >> x1 >> y1 >> x2 >> y2;
            Item item{id, FlatBoundingBox(FlatGeoPoint(x1, y1), FlatGeoPoint(x2, y2))};
            rtree.remove(item);
            std::cout << "size " << rtree.size() << "\n";
        } else if (cmd == "clear") {
            rtree.clear();
            std::cout << "size " << rtree.size() << "\n";
        } else if (cmd == "empty") {
            std::cout << "empty " << (int)rtree.empty() << "\n";
        } else if (cmd == "size") {
            std::cout << "size " << rtree.size() << "\n";
        } else if (cmd == "height") {
            std::cout << "height " << get_tree_height(rtree) << "\n";
        } else if (cmd == "intersects") {
            int x1, y1, x2, y2;
            iss >> x1 >> y1 >> x2 >> y2;
            FlatBoundingBox qbox(FlatGeoPoint(x1, y1), FlatGeoPoint(x2, y2));
            std::vector<int> hits;
            for (auto it = rtree.qbegin(bgi::intersects(qbox)); it != rtree.qend(); ++it) {
                hits.push_back(it->id);
            }
            std::cout << "hits " << hits.size();
            for (int id : hits) std::cout << " " << id;
            std::cout << " size " << rtree.size() << " height " << get_tree_height(rtree) << "\n";
        } else if (cmd == "segment") {
            int sx, sy, ex, ey;
            iss >> sx >> sy >> ex >> ey;
            // segment query in boost geometry: bgi::intersects(segment)
            using Point = FlatGeoPoint;
            using Segment = boost::geometry::model::segment<Point>;
            Segment seg(Point(sx, sy), Point(ex, ey));
            std::vector<int> hits;
            for (auto it = rtree.qbegin(bgi::intersects(seg)); it != rtree.qend(); ++it) {
                hits.push_back(it->id);
            }
            std::cout << "hits " << hits.size();
            for (int id : hits) std::cout << " " << id;
            std::cout << " size " << rtree.size() << " height " << get_tree_height(rtree) << "\n";
        } else if (cmd == "lalgo") {
            // libc++-Algorithmen direkt (covb): Schlüssel mit Index, Ausgabe = Indexfolge (zeigt Gleichstandsreihenfolge)
            std::string kind; int n, m;
            iss >> kind >> n >> m;
            std::vector<std::pair<int, int>> v;
            for (int i = 0; i < n; ++i) { int k; iss >> k; v.emplace_back(k, i); }
            auto lt = [](const std::pair<int, int>& a, const std::pair<int, int>& b) { return a.first < b.first; };
            if (kind == "sort") std::sort(v.begin(), v.end(), lt);
            else if (kind == "partial") std::partial_sort(v.begin(), v.begin() + m, v.end(), lt);
            else if (kind == "nth") std::nth_element(v.begin(), v.begin() + m, v.end(), lt);
            else if (kind == "pushheap") { std::make_heap(v.begin(), v.end() - 1, lt); std::push_heap(v.begin(), v.end(), lt); }
            else if (kind == "popheap") { std::make_heap(v.begin(), v.end(), lt); std::pop_heap(v.begin(), v.end(), lt); }
            else if (kind == "sortheap") { std::make_heap(v.begin(), v.end(), lt); std::sort_heap(v.begin(), v.end(), lt); }
            else if (kind == "ins") { std::sort(v.begin(), v.end(), lt); }
            std::cout << "lalgo";
            for (auto& e : v) std::cout << " " << e.second;
            std::cout << "\n";
        } else if (cmd == "ladv") {
            // covb: Gegner (McIlroy) gegen std::sort erzwingt den Heapsort-Rueckfall; danach frische Sortierung der Schluessel
            int n; iss >> n;
            const int gas = n - 1;
            std::vector<int> val(n, gas);
            int nsolid = 0, candidate = 0; long ncmp = 0;
            std::vector<int> idx(n);
            for (int i = 0; i < n; ++i) idx[i] = i;
            std::sort(idx.begin(), idx.end(), [&](int x, int y) {
                ncmp++;
                if (val[x] == gas && val[y] == gas) { if (x == candidate) val[x] = nsolid++; else val[y] = nsolid++; }
                if (val[x] == gas) candidate = x; else if (val[y] == gas) candidate = y;
                return val[x] < val[y];
            });
            std::vector<std::pair<int, int>> v;
            for (int i = 0; i < n; ++i) v.emplace_back(val[i], i);
            std::sort(v.begin(), v.end(), [](const std::pair<int, int>& a, const std::pair<int, int>& b) { return a.first < b.first; });
            std::cout << "ladv " << ncmp;
            for (auto& e : v) std::cout << " " << e.second;
            std::cout << "\n";
        } else if (cmd == "satisfies_box") {
            int x1, y1, x2, y2, min_id;
            iss >> x1 >> y1 >> x2 >> y2 >> min_id;
            FlatBoundingBox qbox(FlatGeoPoint(x1, y1), FlatGeoPoint(x2, y2));
            std::vector<int> hits;
            auto pred = bgi::intersects(qbox) && bgi::satisfies([min_id](const Item& item) {
                return item.id >= min_id;
            });
            for (auto it = rtree.qbegin(pred); it != rtree.qend(); ++it) {
                hits.push_back(it->id);
            }
            std::cout << "hits " << hits.size();
            for (int id : hits) std::cout << " " << id;
            std::cout << " size " << rtree.size() << " height " << get_tree_height(rtree) << "\n";
        }
    }
    return 0;
}
