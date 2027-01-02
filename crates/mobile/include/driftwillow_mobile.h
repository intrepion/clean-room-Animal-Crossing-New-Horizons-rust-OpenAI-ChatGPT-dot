#ifndef DRIFTWILLOW_MOBILE_H
#define DRIFTWILLOW_MOBILE_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct DwMobileFrameV1 {
    uint32_t valid, indoor;
    int32_t x, z, facing_x, facing_z, width, depth;
    uint64_t tick, coins;
    uint32_t pockets, capacity, active_tool, resting;
} DwMobileFrameV1;
typedef struct DwMobileClockV1 {
    uint32_t valid, date, minute, gameplay_day, phase, season, weather, advanced, watered;
} DwMobileClockV1;
typedef struct DwMobileToolActionV1 {uint32_t valid,kind,code;} DwMobileToolActionV1;
DwMobileToolActionV1 dw_mobile_tool_action(uint64_t id);
typedef struct DwMobileInteractionV1 {uint32_t valid,kind,code;} DwMobileInteractionV1;
DwMobileInteractionV1 dw_mobile_interact(uint64_t id);
/* Packed lower16 item/upper16 count; zero empty, 30 words required. */
size_t dw_mobile_pockets(uint64_t id,uint32_t *out,size_t capacity);
/* Review: [version, charges, fruit count, potted stage, 30 packed slots]; no write when short. */
size_t dw_mobile_snack_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_eat_reviewed(uint64_t id,size_t index,uint32_t expected,uint32_t charges);
uint32_t dw_mobile_activate_pocket(uint64_t id,size_t index,uint32_t expected);
/* Recipe uses stable item ID. Results 0 invalid, 1 built, 2 owned, 3 materials, 4 workbench, 5 full. */
uint32_t dw_mobile_recipe_preview(uint64_t id,uint32_t recipe);
uint32_t dw_mobile_craft_recipe(uint64_t id,uint32_t recipe);
/* Improvement IDs 0..6: bench, expansion, decor, paths, wardrobe, pockets, resident.
 * Prices are coins for 0..3, stamps for 4..5, free for 6. Invalid handle or price ID is UINT32_MAX.
 * Landscape flags: permit bit 0, active bit 1, material bits 8..15, outcome bits 16..23. */
uint32_t dw_mobile_improvement_preview(uint64_t id, uint32_t item);
uint32_t dw_mobile_purchase_improvement(uint64_t id, uint32_t item);
uint32_t dw_mobile_island_stamps(uint64_t id);
uint32_t dw_mobile_landscape_state(uint64_t id);
uint32_t dw_mobile_toggle_landscape(uint64_t id);
uint32_t dw_mobile_select_landscape_material(uint64_t id, uint32_t style);
uint32_t dw_mobile_improvement_cost(uint32_t item);
/* Single-kind sale IDs 0..10; expected is the reviewed total. Donation uses stable pocket item IDs. */
size_t dw_mobile_care_review(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_collection_review(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_mail_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_read_mail(uint64_t id,uint32_t day,uint32_t kind);
size_t dw_mobile_mail_text(uint32_t kind,uint8_t *out,size_t capacity);
size_t dw_mobile_island_events(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_weather_outlook(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_island_review(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_island_review_text(uint32_t index,uint32_t part,uint8_t *out,size_t capacity);
size_t dw_mobile_appearance_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_appearance_change(uint64_t id,uint32_t expected,uint32_t desired);
uint32_t dw_mobile_appearance_palette(uint32_t code,uint32_t index);
size_t dw_mobile_appearance_text(uint32_t group,uint32_t index,uint8_t *out,size_t capacity);
size_t dw_mobile_catch_day_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_catch_day_claim(uint64_t id,uint32_t day);
size_t dw_mobile_trail_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_trail_stamp(uint64_t id,uint32_t day,uint32_t station);
uint32_t dw_mobile_trail_tile(uint32_t station);
size_t dw_mobile_trail_text(uint32_t station,uint8_t *out,size_t capacity);
uint32_t dw_mobile_conversation_code(uint64_t id);
size_t dw_mobile_dialogue_text(uint32_t resident,uint32_t code,uint8_t *out,size_t capacity);
uint32_t dw_mobile_wildlife_mask(uint64_t id);
size_t dw_mobile_wildlife_text(uint32_t index,uint32_t part,uint8_t *out,size_t capacity);
uint32_t dw_mobile_claim_care_reward(uint64_t id,uint32_t day);
size_t dw_mobile_fence_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_change_fence(uint64_t id,uint32_t target,uint32_t expected,uint32_t desired);
size_t dw_mobile_roof_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_change_roof_finish(uint64_t id,uint32_t expected,uint32_t design);
size_t dw_mobile_cultivar_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_plant_cultivar(uint64_t id,uint32_t x,uint32_t z,uint32_t design);
size_t dw_mobile_market_review(uint64_t id,uint64_t *out,size_t capacity);
uint32_t dw_mobile_market_trade(uint64_t id,uint32_t slot,uint32_t price,uint32_t held,uint64_t balance,uint32_t count);
uint32_t dw_mobile_sale_quote(uint64_t id, uint32_t kind);
uint32_t dw_mobile_sell_reviewed(uint64_t id, uint32_t kind, uint32_t expected);
uint32_t dw_mobile_donation_preview(uint64_t id, uint32_t item);
uint32_t dw_mobile_donate(uint64_t id, uint32_t item);
uint32_t dw_mobile_milestone_state(uint64_t id);
uint32_t dw_mobile_milestone_progress(uint64_t id, uint32_t item);
uint32_t dw_mobile_claim_milestone(uint64_t id, uint32_t item);
/* Read-only neighbor quote; confirmation carries the exact reviewed resident/day or errand/day/status/kind. */
typedef struct DwMobileResidentV1 {uint32_t valid,resident,day,line,friendship,shell,flower,fruit,errand,errand_kind,reward;} DwMobileResidentV1;
DwMobileResidentV1 dw_mobile_resident_review(uint64_t id);
uint32_t dw_mobile_gift_reviewed(uint64_t id,uint32_t who,uint32_t day,uint32_t item);
uint32_t dw_mobile_errand_reviewed(uint64_t id,uint32_t day,uint32_t status,uint32_t kind);
/* 24 words: at-chest, stored total, eleven held and eleven stored counts. */
size_t dw_mobile_storage_review(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_storage_review_v4(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_storage_review_v3(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_storage_review_v2(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_storage_preview(uint64_t id,uint32_t kind,uint32_t count,uint32_t deposit);
uint32_t dw_mobile_storage_transfer_reviewed(uint64_t id,uint32_t kind,uint32_t count,uint32_t deposit,uint64_t expected);
typedef struct DwMobileStyleV1 {uint32_t valid,indoors,expanded,layout,decor,outfit,next_layout_status;} DwMobileStyleV1;
DwMobileStyleV1 dw_mobile_style_review(uint64_t id);
uint32_t dw_mobile_change_style(uint64_t id,uint32_t kind,uint32_t expected);
/* 1030 words: outdoor x,z, indoors, day, bench/lantern location, 1024 enhanced tiles. */
size_t dw_mobile_atlas_review(uint64_t id,uint32_t *out,size_t capacity);
/* 28 words: day, discovery/exhibit counts, five records (kind,lifetime,pockets,chest,exhibited). */
size_t dw_mobile_nature_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_rug_style(uint64_t id);
uint32_t dw_mobile_change_rug(uint64_t id,uint32_t expected,uint32_t design);
size_t dw_mobile_rug_pose_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_adjust_rug_pose(uint64_t id,uint32_t candidate,int32_t dx,int32_t dz,uint32_t rotate);
uint32_t dw_mobile_preview_rug_pose(uint64_t id,uint32_t expected,uint32_t desired);
uint32_t dw_mobile_change_rug_pose(uint64_t id,uint32_t expected,uint32_t desired);
size_t dw_mobile_seat_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_preview_seat(uint64_t id,uint32_t expected,uint32_t desired);
uint32_t dw_mobile_change_seat(uint64_t id,uint32_t expected,uint32_t desired);
size_t dw_mobile_table_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_preview_table(uint64_t id,uint32_t expected,uint32_t desired);
uint32_t dw_mobile_change_table(uint64_t id,uint32_t expected,uint32_t desired);
typedef struct DwMobileCameraV1 {uint32_t valid; float sky[3],terrain[16],actor[16];} DwMobileCameraV1;
DwMobileCameraV1 dw_mobile_camera(uint64_t id,uint32_t view,uint32_t width,uint32_t height);
typedef struct DwMobileGeometryV1 {uint64_t token;uint32_t terrain_bytes,actor_bytes,stride,reserved;} DwMobileGeometryV1;
DwMobileGeometryV1 dw_mobile_prepare_geometry(uint64_t id);
size_t dw_mobile_geometry_copy(uint64_t id,uint64_t token,uint32_t kind,uint8_t *out,size_t capacity);
uint32_t dw_mobile_drive(uint64_t id,uint64_t elapsed_ns,int32_t dx,int32_t dz,uint32_t run);
uint32_t dw_mobile_reset_driver(uint64_t id);
/* changed: bit 0 terrain/cottage, bit 1 actor; unchanged token/zero mask needs no upload. */
typedef struct DwMobileGeometryRefreshV1 {DwMobileGeometryV1 geometry;uint32_t changed,reserved;} DwMobileGeometryRefreshV1;
DwMobileGeometryRefreshV1 dw_mobile_refresh_geometry(uint64_t id);
typedef struct DwMobileControlsV1{
 uint32_t valid,running,pockets,camera,pause,pickup_valid,pickup,action_valid,action_tool,action_kind,action_code,catch_valid,catch_code,tool_valid,tool;
} DwMobileControlsV1;
DwMobileControlsV1 dw_mobile_controls(uint64_t id,uint32_t mask);
uint32_t dw_mobile_controls_profile(uint64_t id,uint32_t profile);
int32_t dw_mobile_axis(float value);
uint32_t dw_mobile_abi_version(void);
DwMobileClockV1 dw_mobile_clock(uint64_t id);
DwMobileClockV1 dw_mobile_set_clock(uint64_t id,uint32_t year,uint32_t month,uint32_t day,uint32_t hour,uint32_t minute);
uint64_t dw_mobile_create(uint32_t seed);
uint32_t dw_mobile_destroy(uint64_t id);
uint32_t dw_mobile_step(uint64_t id, int32_t dx, int32_t dz, uint32_t run);
DwMobileFrameV1 dw_mobile_frame(uint64_t id);
uint32_t dw_mobile_tile(uint64_t id, int32_t x, int32_t z);
uint32_t dw_mobile_hint(uint64_t id);
uint32_t dw_mobile_pickup(uint64_t id);
size_t dw_mobile_friendship_review(uint64_t id,uint32_t *out,size_t capacity);
size_t dw_mobile_tool_ring_review(uint64_t id,uint32_t *out,size_t capacity);
uint32_t dw_mobile_choose_tool(uint64_t id,uint32_t expected,uint32_t desired);
uint32_t dw_mobile_cycle_tool(uint64_t id, int32_t direction);
/* A nonzero press token is required to release exactly that gesture. */
uint32_t dw_mobile_net_aiming(uint64_t id);
uint64_t dw_mobile_net_press(uint64_t id);
uint32_t dw_mobile_net_release(uint64_t id,uint64_t token);
uint32_t dw_mobile_net_cancel(uint64_t id);
/* 1024 packed outdoor tiles; capacity in uint32_t elements, null/short queries count. */
size_t dw_mobile_tiles(uint64_t id, uint32_t *out, size_t capacity);
/* Returns required bytes, no NUL. NULL or short capacity never writes.
 * Otherwise out must point to writable storage for required bytes. */
size_t dw_mobile_snapshot(uint64_t id, uint8_t *out, size_t capacity);
/* input must be readable for length bytes when non-null and 1..8192. */
uint32_t dw_mobile_restore(uint64_t id, const uint8_t *input, size_t length);
typedef struct DwMobileBackupV1 {uint32_t valid,gameplay_day,canonical_bytes;DwMobileFrameV1 frame;} DwMobileBackupV1;
/* Both inputs are bounded readable bytes; inspection is read-only. */
DwMobileBackupV1 dw_mobile_inspect_backup(const uint8_t *input,size_t length);
uint32_t dw_mobile_restore_reviewed(uint64_t id,const uint8_t *input,size_t length,const uint8_t *expected,size_t expected_length);
#ifdef __cplusplus
}
#endif
#endif
