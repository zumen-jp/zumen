cmake_minimum_required(VERSION 3.20)
project(zumen_cmake_consumer LANGUAGES C CXX)

if(DEFINED ZUMEN_EXPECTED_VERSION)
    find_package(Zumen ${ZUMEN_EXPECTED_VERSION} EXACT REQUIRED)
else()
    find_package(Zumen REQUIRED)
endif()

add_executable(zumen_c_consumer main.c)
set_target_properties(zumen_c_consumer PROPERTIES
    C_STANDARD 11
    C_STANDARD_REQUIRED ON
    C_EXTENSIONS OFF
)
target_link_libraries(zumen_c_consumer PRIVATE Zumen::zumen)

add_executable(zumen_cpp_consumer main.cpp)
set_target_properties(zumen_cpp_consumer PROPERTIES
    CXX_STANDARD 17
    CXX_STANDARD_REQUIRED ON
    CXX_EXTENSIONS OFF
)
target_link_libraries(zumen_cpp_consumer PRIVATE Zumen::cpp)

if(MSVC)
    target_compile_options(zumen_c_consumer PRIVATE /W4 /WX /utf-8)
    target_compile_options(zumen_cpp_consumer PRIVATE /W4 /WX /utf-8 /EHsc)
else()
    target_compile_options(zumen_c_consumer PRIVATE -Wall -Wextra -Wpedantic -Werror)
    target_compile_options(zumen_cpp_consumer PRIVATE -Wall -Wextra -Wpedantic -Werror)
endif()

if(WIN32)
    foreach(target zumen_c_consumer zumen_cpp_consumer)
        add_custom_command(TARGET ${target} POST_BUILD
            COMMAND ${CMAKE_COMMAND} -E copy_if_different
                "$<TARGET_FILE:Zumen::zumen>"
                "$<TARGET_FILE_DIR:${target}>"
        )
    endforeach()
else()
    set_target_properties(zumen_c_consumer zumen_cpp_consumer PROPERTIES
        BUILD_RPATH "$<TARGET_FILE_DIR:Zumen::zumen>"
    )
endif()
