cmake_minimum_required(VERSION 3.16)
project(download-source)

find_package(ECM 6.0 REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)

find_package(KF6 REQUIRED COMPONENTS FileMetaData CoreAddons)

kcoreaddons_add_plugin(kfilemetadata_downloadsource
    SOURCES src/plugin.cpp src/plugin.hpp
    INSTALL_NAMESPACE "kf6/kfilemetadata")
target_link_libraries(kfilemetadata_downloadsource KF6::FileMetaData)
set_target_properties(kfilemetadata_downloadsource PROPERTIES
    LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin/kf6/kfilemetadata)
