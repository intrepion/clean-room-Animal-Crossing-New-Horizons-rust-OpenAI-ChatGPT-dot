#include "driftwillow_mobile.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(void) {
    assert(dw_mobile_abi_version() == 1);
    uint64_t a = dw_mobile_create(42), b = dw_mobile_create(7);
    assert(a && b && a != b);
    DwMobileFrameV1 before = dw_mobile_frame(a);
    assert(before.valid == 1 && before.x == 16500 && before.capacity == 20);
    assert(dw_mobile_step(a,100,0,0) == 1);
    DwMobileFrameV1 moved = dw_mobile_frame(a);
    assert(moved.x == 16560 && moved.tick == 1);
    assert(dw_mobile_tile(a,16,16) != UINT32_MAX);
    assert(dw_mobile_hint(a) != UINT32_MAX);
    assert(dw_mobile_pickup(a)==0 && dw_mobile_cycle_tool(a,1)==0);
    assert(dw_mobile_hint(0)==UINT32_MAX);
    assert(dw_mobile_controls(a,0).valid==1);
    assert(dw_mobile_controls_profile(a,0)==1);
    assert(dw_mobile_axis(0.5f)==50);
    assert(dw_mobile_controls(0,0).valid==0);
    assert(dw_mobile_drive(a,8000000,0,0,0)==0);
    assert(dw_mobile_reset_driver(a)==1);
    assert(dw_mobile_drive(a,8000000,0,0,0)==0);
    assert(dw_mobile_reset_driver(a)==1);
    DwMobileGeometryV1 geometry=dw_mobile_prepare_geometry(a);
    assert(geometry.token && geometry.stride==24 && geometry.terrain_bytes>0);
    assert(dw_mobile_geometry_copy(a,geometry.token,1,NULL,0)==geometry.terrain_bytes);
    DwMobileGeometryRefreshV1 same=dw_mobile_refresh_geometry(a);
    assert(same.geometry.token==geometry.token && same.changed==0);
    DwMobileCameraV1 camera=dw_mobile_camera(a,0,720,1280);
    assert(camera.valid==1 && camera.terrain[6]>0.0f);
    assert(dw_mobile_camera(a,3,720,1280).valid==0);
    assert(dw_mobile_camera(0,0,720,1280).valid==0);
    assert(dw_mobile_recipe_preview(a,3)==4);assert(dw_mobile_craft_recipe(a,3)==4);
    uint32_t pockets[30]={0};
    assert(dw_mobile_pockets(a,pockets,30)==30);
    assert(dw_mobile_activate_pocket(a,0,pockets[0])==0);
    assert(dw_mobile_activate_pocket(0,0,0)==UINT32_MAX);
    DwMobileInteractionV1 interaction=dw_mobile_interact(a);
    assert(interaction.valid && interaction.kind==0 && interaction.code==0);
    assert(dw_mobile_interact(0).valid==0);
    DwMobileToolActionV1 action=dw_mobile_tool_action(a);
    assert(action.valid && action.kind==0 && action.code==0);
    assert(dw_mobile_tool_action(0).valid==0);
    assert(dw_mobile_net_aiming(a)==0 && dw_mobile_net_press(a)==0);
    assert(dw_mobile_net_release(a,1)==UINT32_MAX && dw_mobile_net_cancel(a)==0);
    uint32_t tiles[1025];
    for (size_t i=0;i<1025;i++) tiles[i]=UINT32_MAX;
    assert(dw_mobile_tiles(a,NULL,0)==1024);
    assert(dw_mobile_tiles(a,tiles,1023)==1024 && tiles[0]==UINT32_MAX);
    assert(dw_mobile_tiles(a,tiles,1024)==1024 && tiles[1024]==UINT32_MAX);
    for(size_t i=0;i<1024;i++) assert(tiles[i]==dw_mobile_tile(a,(int32_t)(i%32),(int32_t)(i/32)));
    DwMobileClockV1 early=dw_mobile_set_clock(a,2027,1,1,4,59);
    assert(early.valid && early.gameplay_day==20261231 && early.advanced);
    DwMobileClockV1 dawn=dw_mobile_set_clock(a,2027,1,1,5,0);
    assert(dawn.gameplay_day==20270101 && dawn.phase==1 && dawn.advanced);
    assert(dw_mobile_set_clock(a,2027,13,1,5,0).valid==0);
    assert(dw_mobile_clock(a).gameplay_day==20270101 && dw_mobile_clock(b).date==20000101);
    size_t len = dw_mobile_snapshot(a,NULL,0);
    assert(len > 0 && len <= 8192);
    uint8_t *save = malloc(len+1);
    assert(save);
    memset(save,0x55,len+1);
    assert(dw_mobile_snapshot(a,save,len-1) == len && save[0] == 0x55);
    assert(dw_mobile_snapshot(a,save,len) == len && save[len] == 0x55);
    assert(dw_mobile_restore(b,save,len) == 1);
    DwMobileFrameV1 imported = dw_mobile_frame(b);
    assert(imported.x == moved.x && imported.tick == moved.tick);
    assert(dw_mobile_restore(b,NULL,len) == 0);
    assert(dw_mobile_destroy(a) == 1 && dw_mobile_frame(a).valid == 0);
    assert(dw_mobile_destroy(b) == 1);
    free(save);
    printf("C ABI verified: portable %zu byte snapshot, frame fields, independent handles and bounded copies\n",len);
    return 0;
}
