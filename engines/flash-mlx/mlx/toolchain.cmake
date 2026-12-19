# mlx-sys 0.7.0 would fetch MLX 0.32.2. The official runtime computes with MLX 0.32.5, and the
# same seed only gives the same song when both use the same kernels. So the build takes the
# source that scripts/desktop/flash-mlx-source.mjs fetched at a pinned commit.
set(FLASH_MLX_SOURCE "${CMAKE_CURRENT_LIST_DIR}/../target/mlx-source")
if(NOT EXISTS "${FLASH_MLX_SOURCE}/CMakeLists.txt")
  message(FATAL_ERROR "The MLX source is missing: run node scripts/desktop/flash-mlx-source.mjs")
endif()
set(FETCHCONTENT_SOURCE_DIR_MLX "${FLASH_MLX_SOURCE}" CACHE PATH "MLX at the pinned commit")
