#define _POSIX_C_SOURCE 200809L
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <sys/resource.h>
#include "driftwillow_mobile.h"
enum {W=480,H=720,BYTES=W*H*4};
static char *read_text(const char *path){
    FILE *f=fopen(path,"rb");assert(f);assert(fseek(f,0,SEEK_END)==0);
    long n=ftell(f);assert(n>0 && n<8192);rewind(f);char *s=calloc((size_t)n+1,1);assert(s);
    assert(fread(s,1,(size_t)n,f)==(size_t)n);fclose(f);return s;
}
static GLuint shader(GLenum type,const char *path){
    char *s=read_text(path);const char *text=s;GLuint id=glCreateShader(type);
    glShaderSource(id,1,&text,NULL);glCompileShader(id);free(s);
    GLint okay=0;glGetShaderiv(id,GL_COMPILE_STATUS,&okay);
    if(!okay){char log[2048]={0};glGetShaderInfoLog(id,sizeof log,NULL,log);fprintf(stderr,"%s\n",log);abort();}
    return id;
}
static GLuint mesh(uint64_t id,uint64_t token,uint32_t kind,uint32_t bytes){
    uint8_t *data=malloc(bytes);assert(data);
    assert(dw_mobile_geometry_copy(id,token,kind,data,bytes)==bytes);
    GLuint buf;glGenBuffers(1,&buf);glBindBuffer(GL_ARRAY_BUFFER,buf);
    glBufferData(GL_ARRAY_BUFFER,bytes,data,GL_STATIC_DRAW);free(data);return buf;
}
static void draw(GLuint buf,uint32_t bytes,GLint location,const float uniform[16]){
    glUniform4fv(location,4,uniform);
    glBindBuffer(GL_ARRAY_BUFFER,buf);glVertexAttribPointer(0,3,GL_FLOAT,GL_FALSE,24,(void*)0);
    glVertexAttribPointer(1,3,GL_FLOAT,GL_FALSE,24,(void*)12);
    glDrawArrays(GL_TRIANGLES,0,(GLsizei)(bytes/24));
}
static size_t different(const unsigned char *a,const unsigned char *b){
    size_t n=0;for(size_t i=0;i<BYTES;i+=4)if(memcmp(a+i,b+i,4))n++;return n;
}
static void render(DwMobileCameraV1 camera,GLuint terrain,GLuint actor,DwMobileGeometryV1 g,GLint loc,unsigned char *out,int show_actor){
    assert(camera.valid);glClearColor(camera.sky[0],camera.sky[1],camera.sky[2],1);
    glClear(GL_COLOR_BUFFER_BIT|GL_DEPTH_BUFFER_BIT);draw(terrain,g.terrain_bytes,loc,camera.terrain);
    if(show_actor)draw(actor,g.actor_bytes,loc,camera.actor);
    glReadPixels(0,0,W,H,GL_RGBA,GL_UNSIGNED_BYTE,out);assert(glGetError()==GL_NO_ERROR);
}
enum {SAMPLES=240,WARM=32};
static uint64_t monotonic_ns(void){
    struct timespec value;assert(clock_gettime(CLOCK_MONOTONIC,&value)==0);
    return (uint64_t)value.tv_sec*UINT64_C(1000000000)+(uint64_t)value.tv_nsec;
}
static int compare_samples(const void *a,const void *b){
    uint64_t lhs=*(const uint64_t*)a,rhs=*(const uint64_t*)b;
    return (lhs>rhs)-(lhs<rhs);
}
static void timed_scene(const char *name,DwMobileCameraV1 camera,GLuint terrain,GLuint actor,DwMobileGeometryV1 g,GLint loc){
    uint64_t submit[SAMPLES],complete[SAMPLES];
    assert(camera.valid);
    for(unsigned i=0;i<SAMPLES+WARM;i++){
        uint64_t start=monotonic_ns();
        glClearColor(camera.sky[0],camera.sky[1],camera.sky[2],1);
        glClear(GL_COLOR_BUFFER_BIT|GL_DEPTH_BUFFER_BIT);
        draw(terrain,g.terrain_bytes,loc,camera.terrain);
        draw(actor,g.actor_bytes,loc,camera.actor);
        uint64_t submitted=monotonic_ns();
        glFinish();
        uint64_t finished=monotonic_ns();
        assert(glGetError()==GL_NO_ERROR);
        if(i>=WARM){submit[i-WARM]=submitted-start;complete[i-WARM]=finished-start;}
    }
    qsort(submit,SAMPLES,sizeof(submit[0]),compare_samples);
    qsort(complete,SAMPLES,sizeof(complete[0]),compare_samples);
    struct rusage usage;assert(getrusage(RUSAGE_SELF,&usage)==0);
    printf("scene=%s resolution=%dx%d samples=%d vertices=%u submit_p50_us=%.3f submit_p95_us=%.3f submit_p99_us=%.3f submit_max_us=%.3f finish_p50_us=%.3f finish_p95_us=%.3f finish_p99_us=%.3f finish_max_us=%.3f peak_rss_kib=%ld\n",
        name,W,H,SAMPLES,(g.terrain_bytes+g.actor_bytes)/24,submit[(SAMPLES-1)/2]/1000.0,submit[(SAMPLES*95+99)/100-1]/1000.0,submit[(SAMPLES*99+99)/100-1]/1000.0,submit[SAMPLES-1]/1000.0,
        complete[(SAMPLES-1)/2]/1000.0,complete[(SAMPLES*95+99)/100-1]/1000.0,complete[(SAMPLES*99+99)/100-1]/1000.0,complete[SAMPLES-1]/1000.0,usage.ru_maxrss);
}
int main(int argc,char **argv){
    assert(argc==4||(argc==5&&!strcmp(argv[4],"--benchmark")));
    int benchmark=argc==5;
    EGLDisplay display=eglGetDisplay(EGL_DEFAULT_DISPLAY);assert(display!=EGL_NO_DISPLAY);
    assert(eglInitialize(display,NULL,NULL));assert(eglBindAPI(EGL_OPENGL_ES_API));
    const EGLint attrs[]={EGL_SURFACE_TYPE,EGL_PBUFFER_BIT,EGL_RENDERABLE_TYPE,EGL_OPENGL_ES3_BIT,EGL_RED_SIZE,8,EGL_GREEN_SIZE,8,EGL_BLUE_SIZE,8,EGL_DEPTH_SIZE,24,EGL_NONE};
    EGLConfig config;EGLint count;assert(eglChooseConfig(display,attrs,&config,1,&count)&&count);
    const EGLint pbuffer[]={EGL_WIDTH,W,EGL_HEIGHT,H,EGL_NONE};
    EGLSurface surface=eglCreatePbufferSurface(display,config,pbuffer);assert(surface!=EGL_NO_SURFACE);
    const EGLint ctx[]={EGL_CONTEXT_CLIENT_VERSION,3,EGL_NONE};
    EGLContext context=eglCreateContext(display,config,EGL_NO_CONTEXT,ctx);assert(context!=EGL_NO_CONTEXT);
    assert(eglMakeCurrent(display,surface,surface,context));
    GLuint program=glCreateProgram(),vs=shader(GL_VERTEX_SHADER,argv[1]),fs=shader(GL_FRAGMENT_SHADER,argv[2]);
    glAttachShader(program,vs);glAttachShader(program,fs);glLinkProgram(program);GLint okay;glGetProgramiv(program,GL_LINK_STATUS,&okay);assert(okay);
    glUseProgram(program);GLint loc=glGetUniformLocation(program,"camera[0]");assert(loc>=0);
    GLuint vao;glGenVertexArrays(1,&vao);glBindVertexArray(vao);glEnableVertexAttribArray(0);glEnableVertexAttribArray(1);
    glViewport(0,0,W,H);glEnable(GL_DEPTH_TEST);glDepthFunc(GL_LESS);
    uint64_t id=dw_mobile_create(42);assert(id);
    DwMobileGeometryV1 g=dw_mobile_prepare_geometry(id);assert(g.token);
    GLuint t=mesh(id,g.token,1,g.terrain_bytes),a=mesh(id,g.token,2,g.actor_bytes);
    unsigned char *first=malloc(BYTES),*second=malloc(BYTES);assert(first&&second);
    DwMobileCameraV1 cam=dw_mobile_camera(id,0,W,H);
    glClearColor(cam.sky[0],cam.sky[1],cam.sky[2],1);glClear(GL_COLOR_BUFFER_BIT|GL_DEPTH_BUFFER_BIT);
    glReadPixels(0,0,W,H,GL_RGBA,GL_UNSIGNED_BYTE,second);
    render(cam,t,a,g,loc,first,0);
    size_t terrain_pixels=different(first,second);assert(terrain_pixels>1000);
    render(cam,t,a,g,loc,second,1);
    size_t actor=different(first,second);assert(actor>10);
    memcpy(first,second,BYTES);
    for(int i=0;i<20;i++)assert(dw_mobile_step(id,100,0,0));
    render(dw_mobile_camera(id,0,W,H),t,a,g,loc,second,1);size_t movement=different(first,second);assert(movement>100);
    memcpy(first,second,BYTES);render(dw_mobile_camera(id,1,W,H),t,a,g,loc,second,1);size_t vista=different(first,second);assert(vista>100);
    memcpy(first,second,BYTES);
    char *fixture=read_text(argv[3]);size_t fixture_size=strlen(fixture);
    while(fixture_size && (fixture[fixture_size-1]=='\n'||fixture[fixture_size-1]=='\r'))fixture_size--;
    assert(dw_mobile_restore(id,(const uint8_t*)fixture,fixture_size)==1);free(fixture);
    assert(dw_mobile_frame(id).indoor);
    DwMobileGeometryV1 interior=dw_mobile_prepare_geometry(id);assert(interior.token && interior.token!=g.token);
    assert(interior.terrain_bytes<g.terrain_bytes);
    GLuint it=mesh(id,interior.token,1,interior.terrain_bytes),ia=mesh(id,interior.token,2,interior.actor_bytes);
    DwMobileCameraV1 room=dw_mobile_camera(id,0,W,H);assert(room.terrain[11]==1.0f);
    render(room,it,ia,interior,loc,second,1);
    size_t indoor=different(first,second);assert(indoor>1000);
    if(benchmark){
        printf("GLES vendor=%s renderer=%s version=%s\n",(const char*)glGetString(GL_VENDOR),(const char*)glGetString(GL_RENDERER),(const char*)glGetString(GL_VERSION));
        timed_scene("island",cam,t,a,g,loc);
        timed_scene("cottage",room,it,ia,interior,loc);
    }
    glDeleteBuffers(1,&it);glDeleteBuffers(1,&ia);
    printf("GLES3 native shader rendered pinned geometry: terrain=%zu actor=%zu moving=%zu camera=%zu indoor=%zu changed pixels, no still saved\n",terrain_pixels,actor,movement,vista,indoor);
    free(first);free(second);glDeleteBuffers(1,&t);glDeleteBuffers(1,&a);glDeleteVertexArrays(1,&vao);glDeleteProgram(program);glDeleteShader(vs);glDeleteShader(fs);
    assert(dw_mobile_destroy(id)==1);eglMakeCurrent(display,EGL_NO_SURFACE,EGL_NO_SURFACE,EGL_NO_CONTEXT);
    eglDestroyContext(display,context);eglDestroySurface(display,surface);eglTerminate(display);return 0;
}
