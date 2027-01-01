#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <sys/resource.h>
#include "driftwillow_mobile.h"
enum { FRAMES=6000 };
static uint64_t nanos(void){
    struct timespec t;assert(clock_gettime(CLOCK_MONOTONIC,&t)==0);
    return (uint64_t)t.tv_sec*UINT64_C(1000000000)+(uint64_t)t.tv_nsec;
}
static int cmp(const void *a,const void *b){
    uint64_t m=*(const uint64_t*)a,n=*(const uint64_t*)b;return (m>n)-(m<n);
}
static void once(void){
    uint64_t id=dw_mobile_create(42);assert(id);
    uint64_t start=nanos();
    DwMobileGeometryRefreshV1 first=dw_mobile_refresh_geometry(id);
    uint64_t initial=nanos()-start;
    assert(first.changed==3 && first.geometry.token);
    uint64_t samples[FRAMES];unsigned changes=0;uint32_t ticks=0;
    for(unsigned i=0;i<FRAMES;i++){
        const int direction=(i/60)%2==0?100:-100;
        uint64_t begin=nanos();
        ticks+=dw_mobile_drive(id,UINT64_C(16666667),direction,0,0);
        DwMobileGeometryRefreshV1 g=dw_mobile_refresh_geometry(id);
        DwMobileCameraV1 camera=dw_mobile_camera(id,0,720,1280);
        samples[i]=nanos()-begin;
        assert(g.geometry.token==first.geometry.token);
        changes+=g.changed!=0;
        assert(camera.valid==1);
    }
    assert(ticks==FRAMES && changes==0);
    qsort(samples,FRAMES,sizeof(samples[0]),cmp);
    struct rusage usage;assert(getrusage(RUSAGE_SELF,&usage)==0);
    long rss=usage.ru_maxrss;
#ifdef __APPLE__
    rss/=1024;
#endif
    printf("frames=%d ticks=%" PRIu32 " updates=%u terrain_bytes=%" PRIu32 " actor_bytes=%" PRIu32 " initial_us=%.2f median_us=%.3f p95_us=%.3f p99_us=%.3f max_us=%.3f peak_rss_kib=%ld\n",FRAMES,ticks,changes,first.geometry.terrain_bytes,first.geometry.actor_bytes,initial/1000.0,samples[(FRAMES-1)/2]/1000.0,samples[(FRAMES*95)/100-1]/1000.0,samples[(FRAMES*99)/100-1]/1000.0,samples[FRAMES-1]/1000.0,rss);
    assert(dw_mobile_destroy(id)==1);
}
enum { ACTION_SAMPLES=512, ACTION_WARMUP=32, BACKUP_LIMIT=8192 };
static size_t read_fixture(const char *path,uint8_t out[BACKUP_LIMIT+1]){
    FILE *f=fopen(path,"rb");assert(f);
    size_t size=fread(out,1,BACKUP_LIMIT+1,f);
    assert(!ferror(f));assert(fclose(f)==0);assert(size>0&&size<=BACKUP_LIMIT);
    while(size>0&&(out[size-1]=='\n'||out[size-1]=='\r'||out[size-1]==' '||out[size-1]=='\t'))size--;
    assert(size>0);return size;
}
static size_t snapshot(uint64_t id,uint8_t out[BACKUP_LIMIT]){
    size_t n=dw_mobile_snapshot(id,NULL,0);assert(n>0&&n<=BACKUP_LIMIT);
    assert(dw_mobile_snapshot(id,out,n)==n);return n;
}
static void report_actions(const char *name,uint64_t samples[ACTION_SAMPLES],unsigned mesh_updates){
    qsort(samples,ACTION_SAMPLES,sizeof(samples[0]),cmp);
    struct rusage usage;assert(getrusage(RUSAGE_SELF,&usage)==0);
    long rss=usage.ru_maxrss;
#ifdef __APPLE__
    rss/=1024;
#endif
    printf("workload=%s samples=%d mesh_updates=%u median_us=%.3f p95_us=%.3f p99_us=%.3f max_us=%.3f peak_rss_kib=%ld\n",
        name,ACTION_SAMPLES,mesh_updates,samples[(ACTION_SAMPLES-1)/2]/1000.0,
        samples[(ACTION_SAMPLES*95+99)/100-1]/1000.0,samples[(ACTION_SAMPLES*99+99)/100-1]/1000.0,
        samples[ACTION_SAMPLES-1]/1000.0,rss);
}
static uint64_t chest_expected(const uint32_t words[24]){
    return (uint64_t)words[2]|((uint64_t)words[13]<<16)|((uint64_t)words[1]<<32);
}
static void chest_and_backup(void){
    uint8_t fixture[BACKUP_LIMIT+1],before[BACKUP_LIMIT],after[BACKUP_LIMIT],old[BACKUP_LIMIT+1];
    size_t len=read_fixture("web/tests/fixtures/dw38-stored-shell.hex",fixture);
    uint64_t id=dw_mobile_create(42);assert(id&&dw_mobile_restore(id,fixture,len));
    size_t canonical=snapshot(id,before);
    DwMobileGeometryRefreshV1 first=dw_mobile_refresh_geometry(id);
    assert(first.changed==3);
    uint64_t samples[ACTION_SAMPLES];uint32_t words[24];
    for(unsigned i=0;i<ACTION_WARMUP+ACTION_SAMPLES;i++){
        uint64_t start=nanos();
        assert(dw_mobile_storage_review(id,words,24)==24&&words[0]&&words[13]>0);
        uint64_t expected=chest_expected(words);
        assert(dw_mobile_storage_preview(id,1,1,0)==1);
        assert(dw_mobile_storage_transfer_reviewed(id,1,1,0,expected)==1);
        assert(dw_mobile_storage_transfer_reviewed(id,1,1,0,expected)==7);
        assert(dw_mobile_storage_review(id,words,24)==24);
        assert(dw_mobile_storage_transfer_reviewed(id,1,1,1,chest_expected(words))==1);
        DwMobileGeometryRefreshV1 same=dw_mobile_refresh_geometry(id);
        uint64_t elapsed=nanos()-start;
        assert(same.changed==0&&same.geometry.token==first.geometry.token);
        if(i>=ACTION_WARMUP)samples[i-ACTION_WARMUP]=elapsed;
    }
    assert(snapshot(id,after)==canonical&&!memcmp(before,after,canonical));
    report_actions("chest_review_withdraw_stale_deposit",samples,0);
    size_t old_len=read_fixture("web/tests/fixtures/v0.22-sold-retained.hex",old);
    for(unsigned i=0;i<ACTION_WARMUP+ACTION_SAMPLES;i++){
        uint64_t start=nanos();
        DwMobileBackupV1 inspect=dw_mobile_inspect_backup(old,old_len);
        uint32_t result=dw_mobile_restore_reviewed(id,old,old_len,old,old_len);
        uint64_t elapsed=nanos()-start;
        assert(inspect.valid&&inspect.frame.coins==40&&result==3);
        if(i>=ACTION_WARMUP)samples[i-ACTION_WARMUP]=elapsed;
    }
    assert(snapshot(id,after)==canonical&&!memcmp(before,after,canonical));
    report_actions("backup_inspect_and_stale_restore",samples,0);
    assert(dw_mobile_destroy(id)==1);
}
static void style_workload(const char *path,uint32_t kind,uint32_t expected_flag,const char *name){
    uint8_t fixture[BACKUP_LIMIT+1];
    size_t len=read_fixture(path,fixture);
    uint64_t id=dw_mobile_create(42);assert(id&&dw_mobile_restore(id,fixture,len));
    DwMobileStyleV1 r=dw_mobile_style_review(id);
    assert(r.valid);
    if(!r.indoors){DwMobileInteractionV1 entry=dw_mobile_interact(id);assert(entry.valid&&entry.kind==2&&entry.code==1);}
    DwMobileGeometryRefreshV1 first=dw_mobile_refresh_geometry(id);assert(first.changed==3);
    uint64_t samples[ACTION_SAMPLES];
    for(unsigned i=0;i<ACTION_WARMUP+ACTION_SAMPLES;i++){
        uint64_t start=nanos();
        r=dw_mobile_style_review(id);
        assert(r.valid&&r.indoors);
        assert(dw_mobile_change_style(id,kind,kind==1?r.decor:r.outfit)==1);
        DwMobileGeometryRefreshV1 changed=dw_mobile_refresh_geometry(id);
        uint64_t elapsed=nanos()-start;
        assert(changed.changed==expected_flag);
        if(i>=ACTION_WARMUP)samples[i-ACTION_WARMUP]=elapsed;
    }
    report_actions(name,samples,ACTION_SAMPLES);
    assert(dw_mobile_destroy(id)==1);
}
int main(void){
    for(int i=0;i<3;i++)once();
    chest_and_backup();
    style_workload("web/tests/fixtures/dw41-decor.hex",1,1,"wallpaper_terrain_only");
    style_workload("web/tests/fixtures/dw53-wardrobe.hex",2,2,"outfit_actor_only");
    return 0;
}
