pragma Singleton
import QtQuick
import bench

QtObject { function cagir(i) { return JSON.parse(Arka.cagir(JSON.stringify(i))) } }
