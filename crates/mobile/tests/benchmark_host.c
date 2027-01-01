#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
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
int main(void){for(int i=0;i<3;i++)once();return 0;}
