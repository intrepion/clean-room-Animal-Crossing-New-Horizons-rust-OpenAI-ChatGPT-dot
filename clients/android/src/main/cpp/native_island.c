// Original JNI adapter; Java arrays are copied only at the explicit boundary.
#include <jni.h>
#include <stdint.h>
#include "driftwillow_mobile.h"

JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_abiVersion(JNIEnv *env,jclass cls){
    (void)env;(void)cls;return (jint)dw_mobile_abi_version();
}
JNIEXPORT jlong JNICALL Java_org_intrepion_driftwillow_NativeIsland_create(JNIEnv *env,jclass cls,jint seed){
    (void)env;(void)cls;return (jlong)dw_mobile_create((uint32_t)seed);
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_destroy(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;return dw_mobile_destroy((uint64_t)handle)?JNI_TRUE:JNI_FALSE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_step(JNIEnv *env,jclass cls,jlong handle,jint dx,jint dz,jboolean run){
    (void)env;(void)cls;return dw_mobile_step((uint64_t)handle,dx,dz,run==JNI_TRUE)?JNI_TRUE:JNI_FALSE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_tile(JNIEnv *env,jclass cls,jlong handle,jint x,jint z){
    (void)env;(void)cls;uint32_t value=dw_mobile_tile((uint64_t)handle,x,z);return value==UINT32_MAX?-1:(jint)value;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillFrame(JNIEnv *env,jclass cls,jlong handle,jlongArray output){
    (void)cls;
    if(output==NULL||(*env)->GetArrayLength(env,output)<14)return JNI_FALSE;
    DwMobileFrameV1 f=dw_mobile_frame((uint64_t)handle);
    if(!f.valid)return JNI_FALSE;
    // Fixed caller-owned array; no Java object or JNI array is allocated each frame.
    jlong fields[14]={f.valid,f.indoor,f.x,f.z,f.facing_x,f.facing_z,f.width,f.depth,(jlong)f.tick,(jlong)f.coins,f.pockets,f.capacity,f.active_tool,f.resting};
    (*env)->SetLongArrayRegion(env,output,0,14,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillTiles(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;
    if(output==NULL||(*env)->GetArrayLength(env,output)<1024)return JNI_FALSE;
    uint32_t packed[1024];
    if(dw_mobile_tiles((uint64_t)handle,packed,1024)!=1024)return JNI_FALSE;
    jint values[1024];
    for(size_t i=0;i<1024;i++)values[i]=(jint)packed[i];
    (*env)->SetIntArrayRegion(env,output,0,1024,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_hint(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t value=dw_mobile_hint((uint64_t)handle);return value==UINT32_MAX?-1:(jint)value;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_pickup(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t value=dw_mobile_pickup((uint64_t)handle);return value==UINT32_MAX?-1:(jint)value;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillFriendshipReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<5)return JNI_FALSE;
    uint32_t words[5];if(dw_mobile_friendship_review((uint64_t)handle,words,5)!=5)return JNI_FALSE;
    jint values[5];for(size_t i=0;i<5;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,5,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillToolRing(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<4)return JNI_FALSE;
    uint32_t words[4];if(dw_mobile_tool_ring_review((uint64_t)handle,words,4)!=4)return JNI_FALSE;
    jint values[4];for(size_t i=0;i<4;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,4,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_chooseTool(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t code=dw_mobile_choose_tool((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_cycleTool(JNIEnv *env,jclass cls,jlong handle,jint direction){
    (void)env;(void)cls;uint32_t value=dw_mobile_cycle_tool((uint64_t)handle,direction);return value==UINT32_MAX?-1:(jint)value;
}
static jboolean store_clock(JNIEnv *env,jintArray output,DwMobileClockV1 f){
    if(!f.valid)return JNI_FALSE;
    jint values[9]={(jint)f.valid,(jint)f.date,(jint)f.minute,(jint)f.gameplay_day,(jint)f.phase,(jint)f.season,(jint)f.weather,(jint)f.advanced,(jint)f.watered};
    (*env)->SetIntArrayRegion(env,output,0,9,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_clock(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<9)return JNI_FALSE;
    return store_clock(env,output,dw_mobile_clock((uint64_t)handle));
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_setClock(JNIEnv *env,jclass cls,jlong handle,jint year,jint month,jint day,jint hour,jint minute,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<9)return JNI_FALSE;
    return store_clock(env,output,dw_mobile_set_clock((uint64_t)handle,(uint32_t)year,(uint32_t)month,(uint32_t)day,(uint32_t)hour,(uint32_t)minute));
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_netAiming(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t v=dw_mobile_net_aiming((uint64_t)handle);return v==UINT32_MAX?-1:(jint)v;
}
JNIEXPORT jlong JNICALL Java_org_intrepion_driftwillow_NativeIsland_netPress(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;return (jlong)dw_mobile_net_press((uint64_t)handle);
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_netRelease(JNIEnv *env,jclass cls,jlong handle,jlong token){
    (void)env;(void)cls;uint32_t v=dw_mobile_net_release((uint64_t)handle,(uint64_t)token);return v==UINT32_MAX?-1:(jint)v;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_netCancel(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t v=dw_mobile_net_cancel((uint64_t)handle);return v==UINT32_MAX?-1:(jint)v;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_toolAction(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<3)return JNI_FALSE;
    DwMobileToolActionV1 result=dw_mobile_tool_action((uint64_t)handle);
    if(!result.valid)return JNI_FALSE;
    jint fields[3]={(jint)result.valid,(jint)result.kind,(jint)result.code};
    (*env)->SetIntArrayRegion(env,output,0,3,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_interact(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<3)return JNI_FALSE;
    DwMobileInteractionV1 result=dw_mobile_interact((uint64_t)handle);
    if(!result.valid)return JNI_FALSE;
    jint fields[3]={(jint)result.valid,(jint)result.kind,(jint)result.code};
    (*env)->SetIntArrayRegion(env,output,0,3,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillPockets(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<30)return JNI_FALSE;
    uint32_t packed[30];if(dw_mobile_pockets((uint64_t)handle,packed,30)!=30)return JNI_FALSE;
    jint values[30];for(size_t i=0;i<30;i++)values[i]=(jint)packed[i];
    (*env)->SetIntArrayRegion(env,output,0,30,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillSnackReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<34)return JNI_FALSE;
    uint32_t packed[34];if(dw_mobile_snack_review((uint64_t)handle,packed,34)!=34)return JNI_FALSE;
    jint values[34];for(size_t i=0;i<34;i++)values[i]=(jint)packed[i];
    (*env)->SetIntArrayRegion(env,output,0,34,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_eatReviewed(JNIEnv *env,jclass cls,jlong handle,jint index,jint expected,jint charges){
    (void)env;(void)cls;if(index<0||charges<0)return -1;
    uint32_t code=dw_mobile_eat_reviewed((uint64_t)handle,(size_t)index,(uint32_t)expected,(uint32_t)charges);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_activatePocket(JNIEnv *env,jclass cls,jlong handle,jint index,jint expected){
    (void)env;(void)cls;if(index<0)return -1;
    uint32_t code=dw_mobile_activate_pocket((uint64_t)handle,(size_t)index,(uint32_t)expected);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_recipePreview(JNIEnv *env,jclass cls,jlong handle,jint recipe){
    (void)env;(void)cls;uint32_t code=dw_mobile_recipe_preview((uint64_t)handle,(uint32_t)recipe);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_craftRecipe(JNIEnv *env,jclass cls,jlong handle,jint recipe){
    (void)env;(void)cls;uint32_t code=dw_mobile_craft_recipe((uint64_t)handle,(uint32_t)recipe);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_improvementPreview(JNIEnv *env,jclass cls,jlong handle,jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_improvement_preview((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_purchaseImprovement(JNIEnv *env,jclass cls,jlong handle,jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_purchase_improvement((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_islandStamps(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t code=dw_mobile_island_stamps((uint64_t)handle);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_landscapeState(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t code=dw_mobile_landscape_state((uint64_t)handle);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_toggleLandscape(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t code=dw_mobile_toggle_landscape((uint64_t)handle);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_selectLandscapeMaterial(JNIEnv *env,jclass cls,jlong handle,jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_select_landscape_material((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_improvementCost(JNIEnv *env,jclass cls,jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_improvement_cost((uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillCareReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<8)return JNI_FALSE;
    uint32_t words[8];if(dw_mobile_care_review((uint64_t)handle,words,8)!=8)return JNI_FALSE;
    jint fields[8];for(size_t i=0;i<8;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,8,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillCollectionReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<20)return JNI_FALSE;
    uint32_t words[20];if(dw_mobile_collection_review((uint64_t)handle,words,20)!=20)return JNI_FALSE;
    jint fields[20];for(size_t i=0;i<20;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,20,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillMailReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<18)return JNI_FALSE;
    uint32_t words[18];if(dw_mobile_mail_review((uint64_t)handle,words,18)!=18)return JNI_FALSE;
    jint fields[18];for(size_t i=0;i<18;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,18,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_readMail(JNIEnv *env,jclass cls,jlong handle,jint day,jint kind){
    (void)env;(void)cls;uint32_t r=dw_mobile_read_mail((uint64_t)handle,(uint32_t)day,(uint32_t)kind);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_mailText(JNIEnv *env,jclass cls,jint kind){
    (void)cls;uint8_t bytes[129];size_t n=dw_mobile_mail_text((uint32_t)kind,bytes,128);
    if(!n||n>128)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillIslandEvents(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<10)return JNI_FALSE;
    uint32_t words[10];if(dw_mobile_island_events((uint64_t)handle,words,10)!=10)return JNI_FALSE;
    jint values[10];for(size_t i=0;i<10;i++)values[i]=words[i]==UINT32_MAX?-1:(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,10,values);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_weatherOutlook(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<6)return 0;
    uint32_t words[6];if(dw_mobile_weather_outlook((uint64_t)handle,words,6)!=6)return 0;
    jint values[6];for(size_t i=0;i<6;i++)values[i]=words[i]==UINT32_MAX?-1:(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,6,values);return 1;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillIslandReview(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<8)return JNI_FALSE;
    uint32_t words[8];if(dw_mobile_island_review((uint64_t)handle,words,8)!=8)return JNI_FALSE;
    jint values[8];for(size_t i=0;i<8;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,8,values);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_islandReviewText(JNIEnv *env,jclass cls,jint index,jint part){
    (void)cls;uint8_t bytes[129];size_t n=dw_mobile_island_review_text((uint32_t)index,(uint32_t)part,bytes,128);
    if(!n||n>128)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillAppearanceReview(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<2)return JNI_FALSE;
    uint32_t words[2];if(dw_mobile_appearance_review((uint64_t)handle,words,2)!=2)return JNI_FALSE;
    jint values[2];for(size_t i=0;i<2;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,2,values);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeAppearance(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t r=dw_mobile_appearance_change((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_appearancePalette(JNIEnv *env,jclass cls,jint code,jint index){
    (void)env;(void)cls;uint32_t r=dw_mobile_appearance_palette((uint32_t)code,(uint32_t)index);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_appearanceText(JNIEnv *env,jclass cls,jint group,jint index){
    (void)cls;uint8_t bytes[65];size_t n=dw_mobile_appearance_text((uint32_t)group,(uint32_t)index,bytes,64);
    if(!n||n>64)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillCatchDayReview(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<6)return JNI_FALSE;
    uint32_t words[6];if(dw_mobile_catch_day_review((uint64_t)handle,words,6)!=6)return JNI_FALSE;
    jint values[6];for(size_t i=0;i<6;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,6,values);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_claimCatchDay(JNIEnv *env,jclass cls,jlong handle,jint day){
    (void)env;(void)cls;uint32_t r=dw_mobile_catch_day_claim((uint64_t)handle,(uint32_t)day);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillTrailReview(JNIEnv *env,jclass cls,jlong handle,jintArray out){
    (void)cls;if(!out||(*env)->GetArrayLength(env,out)<5)return JNI_FALSE;
    uint32_t words[5];if(dw_mobile_trail_review((uint64_t)handle,words,5)!=5)return JNI_FALSE;
    jint values[5];for(size_t i=0;i<5;i++)values[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,out,0,5,values);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_stampTrail(JNIEnv *env,jclass cls,jlong handle,jint day,jint station){
    (void)env;(void)cls;uint32_t r=dw_mobile_trail_stamp((uint64_t)handle,(uint32_t)day,(uint32_t)station);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_trailTile(JNIEnv *env,jclass cls,jint station){
    (void)env;(void)cls;return (jint)dw_mobile_trail_tile((uint32_t)station);
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_trailText(JNIEnv *env,jclass cls,jint station){
    (void)cls;uint8_t bytes[65];size_t n=dw_mobile_trail_text((uint32_t)station,bytes,64);
    if(!n||n>64)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_conversationCode(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t r=dw_mobile_conversation_code((uint64_t)handle);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_dialogueText(JNIEnv *env,jclass cls,jint resident,jint code){
    (void)cls;uint8_t bytes[129];size_t n=dw_mobile_dialogue_text((uint32_t)resident,(uint32_t)code,bytes,128);
    if(!n||n>128)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_wildlifeMask(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t r=dw_mobile_wildlife_mask((uint64_t)handle);return r==UINT32_MAX?-1:(jint)r;
}
JNIEXPORT jstring JNICALL Java_org_intrepion_driftwillow_NativeIsland_wildlifeText(JNIEnv *env,jclass cls,jint index,jint part){
    (void)cls;uint8_t bytes[65];size_t n=dw_mobile_wildlife_text((uint32_t)index,(uint32_t)part,bytes,64);
    if(!n||n>64)return NULL;
    bytes[n]=0;return (*env)->NewStringUTF(env,(const char*)bytes);
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_claimCareReward(JNIEnv *env,jclass cls,jlong handle,jint day){
    (void)env;(void)cls;uint32_t code=dw_mobile_claim_care_reward((uint64_t)handle,(uint32_t)day);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillFenceReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<7)return JNI_FALSE;
    uint32_t words[7];if(dw_mobile_fence_review((uint64_t)handle,words,7)!=7)return JNI_FALSE;
    jint fields[7];for(size_t i=0;i<7;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,7,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeFence(JNIEnv *env,jclass cls,jlong handle,jint target,jint expected,jint desired){
    (void)env;(void)cls;uint32_t code=dw_mobile_change_fence((uint64_t)handle,(uint32_t)target,(uint32_t)expected,(uint32_t)desired);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillRoofReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<3)return JNI_FALSE;
    uint32_t words[3];if(dw_mobile_roof_review((uint64_t)handle,words,3)!=3)return JNI_FALSE;
    jint fields[3];for(size_t i=0;i<3;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,3,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeRoofFinish(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t code=dw_mobile_change_roof_finish((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillCultivarReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<5)return JNI_FALSE;
    uint32_t words[5];if(dw_mobile_cultivar_review((uint64_t)handle,words,5)!=5)return JNI_FALSE;
    jint fields[5];for(size_t i=0;i<5;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,5,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_plantCultivar(JNIEnv *env,jclass cls,jlong handle,jint x,jint z,jint design){
    (void)env;(void)cls;uint32_t code=dw_mobile_plant_cultivar((uint64_t)handle,(uint32_t)x,(uint32_t)z,(uint32_t)design);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillMarketReview(JNIEnv *env,jclass cls,jlong handle,jlongArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<9)return JNI_FALSE;
    uint64_t words[9];if(dw_mobile_market_review((uint64_t)handle,words,9)!=9)return JNI_FALSE;
    jlong fields[9];for(size_t i=0;i<9;i++)fields[i]=(jlong)words[i];
    (*env)->SetLongArrayRegion(env,output,0,9,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_marketTrade(JNIEnv *env,jclass cls,jlong handle,jint slot,jint price,jint held,jlong balance,jint count){
    (void)env;(void)cls;uint32_t code=dw_mobile_market_trade((uint64_t)handle,(uint32_t)slot,(uint32_t)price,(uint32_t)held,(uint64_t)balance,(uint32_t)count);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_saleQuote(JNIEnv *env, jclass cls, jlong handle, jint kind){
    (void)env;(void)cls;uint32_t code=dw_mobile_sale_quote((uint64_t)handle, (uint32_t)kind);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_sellReviewed(JNIEnv *env, jclass cls, jlong handle, jint kind, jint expected){
    (void)env;(void)cls;uint32_t code=dw_mobile_sell_reviewed((uint64_t)handle, (uint32_t)kind, (uint32_t)expected);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_donationPreview(JNIEnv *env, jclass cls, jlong handle, jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_donation_preview((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_donate(JNIEnv *env, jclass cls, jlong handle, jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_donate((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_milestoneState(JNIEnv *env, jclass cls, jlong handle){
    (void)env;(void)cls;uint32_t code=dw_mobile_milestone_state((uint64_t)handle);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_milestoneProgress(JNIEnv *env, jclass cls, jlong handle, jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_milestone_progress((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_claimMilestone(JNIEnv *env, jclass cls, jlong handle, jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_claim_milestone((uint64_t)handle, (uint32_t)item);
    return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillResidentReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<11)return JNI_FALSE;
    DwMobileResidentV1 r=dw_mobile_resident_review((uint64_t)handle);
    if(!r.valid)return JNI_FALSE;
    jint fields[11]={(jint)r.valid,(jint)r.resident,(jint)r.day,(jint)r.line,(jint)r.friendship,(jint)r.shell,(jint)r.flower,(jint)r.fruit,(jint)r.errand,(jint)r.errand_kind,(jint)r.reward};
    (*env)->SetIntArrayRegion(env,output,0,11,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_giftReviewed(JNIEnv *env,jclass cls,jlong handle,jint who,jint day,jint item){
    (void)env;(void)cls;uint32_t code=dw_mobile_gift_reviewed((uint64_t)handle,(uint32_t)who,(uint32_t)day,(uint32_t)item);return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_errandReviewed(JNIEnv *env,jclass cls,jlong handle,jint day,jint status,jint kind){
    (void)env;(void)cls;uint32_t code=dw_mobile_errand_reviewed((uint64_t)handle,(uint32_t)day,(uint32_t)status,(uint32_t)kind);return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillStorageReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<24)return JNI_FALSE;
    uint32_t words[24];
    if(dw_mobile_storage_review((uint64_t)handle,words,24)!=24)return JNI_FALSE;
    jint fields[24];for(size_t i=0;i<24;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,24,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillStorageReviewV2(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<26)return JNI_FALSE;
    uint32_t words[26];
    if(dw_mobile_storage_review_v2((uint64_t)handle,words,26)!=26)return JNI_FALSE;
    jint fields[26];for(size_t i=0;i<26;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,26,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillStorageReviewV3(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<27)return JNI_FALSE;
    uint32_t words[27];if(dw_mobile_storage_review_v3((uint64_t)handle,words,27)!=27)return JNI_FALSE;
    jint fields[27];for(size_t i=0;i<27;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,27,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillStorageReviewV4(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<51)return JNI_FALSE;
    uint32_t words[51];if(dw_mobile_storage_review_v4((uint64_t)handle,words,51)!=51)return JNI_FALSE;
    jint fields[51];for(size_t i=0;i<51;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,51,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_storagePreview(JNIEnv *env,jclass cls,jlong handle,jint kind,jint count,jboolean deposit){
    (void)env;(void)cls;uint32_t code=dw_mobile_storage_preview((uint64_t)handle,(uint32_t)kind,(uint32_t)count,deposit==JNI_TRUE);return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_storageTransferReviewed(JNIEnv *env,jclass cls,jlong handle,jint kind,jint count,jboolean deposit,jlong expected){
    (void)env;(void)cls;uint32_t code=dw_mobile_storage_transfer_reviewed((uint64_t)handle,(uint32_t)kind,(uint32_t)count,deposit==JNI_TRUE,(uint64_t)expected);return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillStyleReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<7)return JNI_FALSE;
    DwMobileStyleV1 r=dw_mobile_style_review((uint64_t)handle);
    if(!r.valid)return JNI_FALSE;
    jint fields[7]={(jint)r.valid,(jint)r.indoors,(jint)r.expanded,(jint)r.layout,(jint)r.decor,(jint)r.outfit,(jint)r.next_layout_status};
    (*env)->SetIntArrayRegion(env,output,0,7,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeStyle(JNIEnv *env,jclass cls,jlong handle,jint kind,jint expected){
    (void)env;(void)cls;uint32_t code=dw_mobile_change_style((uint64_t)handle,(uint32_t)kind,(uint32_t)expected);return code==UINT32_MAX?-1:(jint)code;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillAtlasReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<1030)return JNI_FALSE;
    uint32_t words[1030];if(dw_mobile_atlas_review((uint64_t)handle,words,1030)!=1030)return JNI_FALSE;
    jint fields[1030];for(size_t i=0;i<1030;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,1030,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillNatureReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<28)return JNI_FALSE;
    uint32_t words[28];if(dw_mobile_nature_review((uint64_t)handle,words,28)!=28)return JNI_FALSE;
    jint fields[28];for(size_t i=0;i<28;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,28,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_rugStyle(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;uint32_t result=dw_mobile_rug_style((uint64_t)handle);return result==UINT32_MAX?-1:(jint)result;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeRug(JNIEnv *env,jclass cls,jlong handle,jint expected,jint design){
    (void)env;(void)cls;uint32_t result=dw_mobile_change_rug((uint64_t)handle,(uint32_t)expected,(uint32_t)design);return result==UINT32_MAX?-1:(jint)result;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillRugPose(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<7)return JNI_FALSE;
    uint32_t words[7];if(dw_mobile_rug_pose_review((uint64_t)handle,words,7)!=7)return JNI_FALSE;
    jint fields[7];for(size_t i=0;i<7;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,7,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_adjustRugPose(JNIEnv *env,jclass cls,jlong handle,jint candidate,jint dx,jint dz,jboolean rotate){
    (void)env;(void)cls;uint32_t c=dw_mobile_adjust_rug_pose((uint64_t)handle,(uint32_t)candidate,(int32_t)dx,(int32_t)dz,rotate?1:0);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_previewRugPose(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_preview_rug_pose((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeRugPose(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_change_rug_pose((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillSeatReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<9)return JNI_FALSE;
    uint32_t words[9];if(dw_mobile_seat_review((uint64_t)handle,words,9)!=9)return JNI_FALSE;
    jint fields[9];for(size_t i=0;i<9;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,9,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_previewSeat(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_preview_seat((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeSeat(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_change_seat((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillTableReview(JNIEnv *env,jclass cls,jlong handle,jintArray output){
    (void)cls;if(!output||(*env)->GetArrayLength(env,output)<7)return JNI_FALSE;
    uint32_t words[7];if(dw_mobile_table_review((uint64_t)handle,words,7)!=7)return JNI_FALSE;
    jint fields[7];for(size_t i=0;i<7;i++)fields[i]=(jint)words[i];
    (*env)->SetIntArrayRegion(env,output,0,7,fields);return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_previewTable(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_preview_table((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_changeTable(JNIEnv *env,jclass cls,jlong handle,jint expected,jint desired){
    (void)env;(void)cls;uint32_t c=dw_mobile_change_table((uint64_t)handle,(uint32_t)expected,(uint32_t)desired);return c==UINT32_MAX?-1:(jint)c;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillCamera(JNIEnv *env,jclass cls,jlong handle,jint view,jint width,jint height,jfloatArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<35||width<0||height<0)return JNI_FALSE;
    DwMobileCameraV1 f=dw_mobile_camera((uint64_t)handle,(uint32_t)view,(uint32_t)width,(uint32_t)height);
    if(!f.valid)return JNI_FALSE;
    jfloat out[35];
    for(size_t i=0;i<3;i++)out[i]=f.sky[i];
    for(size_t i=0;i<16;i++){out[3+i]=f.terrain[i];out[19+i]=f.actor[i];}
    (*env)->SetFloatArrayRegion(env,output,0,35,out);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_prepareGeometry(JNIEnv *env,jclass cls,jlong handle,jlongArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<4)return JNI_FALSE;
    DwMobileGeometryV1 g=dw_mobile_prepare_geometry((uint64_t)handle);if(!g.token)return JNI_FALSE;
    jlong v[4]={(jlong)g.token,(jlong)g.terrain_bytes,(jlong)g.actor_bytes,(jlong)g.stride};
    (*env)->SetLongArrayRegion(env,output,0,4,v);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_fillGeometry(JNIEnv *env,jclass cls,jlong handle,jlong token,jint kind,jobject output){
    (void)cls;if(output==NULL)return JNI_FALSE;
    void *ptr=(*env)->GetDirectBufferAddress(env,output);
    jlong cap=(*env)->GetDirectBufferCapacity(env,output);
    if(ptr==NULL||cap<0)return JNI_FALSE;
    size_t required=dw_mobile_geometry_copy((uint64_t)handle,(uint64_t)token,(uint32_t)kind,NULL,0);
    if(!required||(uint64_t)cap<required)return JNI_FALSE;
    return dw_mobile_geometry_copy((uint64_t)handle,(uint64_t)token,(uint32_t)kind,(uint8_t*)ptr,(size_t)cap)==required?JNI_TRUE:JNI_FALSE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_drive(JNIEnv *env,jclass cls,jlong handle,jlong elapsed,jint dx,jint dz,jboolean run){
    (void)env;(void)cls;if(elapsed<0)return -1;
    uint32_t count=dw_mobile_drive((uint64_t)handle,(uint64_t)elapsed,(int32_t)dx,(int32_t)dz,run?1:0);
    return count==UINT32_MAX?-1:(jint)count;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_resetDriver(JNIEnv *env,jclass cls,jlong handle){
    (void)env;(void)cls;return dw_mobile_reset_driver((uint64_t)handle)==1?JNI_TRUE:JNI_FALSE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_refreshGeometry(JNIEnv *env,jclass cls,jlong handle,jlongArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<5)return JNI_FALSE;
    DwMobileGeometryRefreshV1 r=dw_mobile_refresh_geometry((uint64_t)handle);DwMobileGeometryV1 g=r.geometry;
    if(!g.token)return JNI_FALSE;
    jlong v[5]={(jlong)g.token,(jlong)g.terrain_bytes,(jlong)g.actor_bytes,(jlong)g.stride,(jlong)r.changed};
    (*env)->SetLongArrayRegion(env,output,0,5,v);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_controls(JNIEnv *env,jclass cls,jlong handle,jint mask,jintArray output){
    (void)cls;if(output==NULL||(*env)->GetArrayLength(env,output)<15)return JNI_FALSE;
    DwMobileControlsV1 r=dw_mobile_controls((uint64_t)handle,(uint32_t)mask);if(!r.valid)return JNI_FALSE;
    jint values[15]={(jint)r.valid,(jint)r.running,(jint)r.pockets,(jint)r.camera,(jint)r.pause,(jint)r.pickup_valid,(jint)r.pickup,(jint)r.action_valid,(jint)r.action_tool,(jint)r.action_kind,(jint)r.action_code,(jint)r.catch_valid,(jint)r.catch_code,(jint)r.tool_valid,(jint)r.tool};
    (*env)->SetIntArrayRegion(env,output,0,15,values);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_setControlProfile(JNIEnv *env,jclass cls,jlong handle,jint profile){
    (void)env;(void)cls;return dw_mobile_controls_profile((uint64_t)handle,(uint32_t)profile)==1?JNI_TRUE:JNI_FALSE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_axis(JNIEnv *env,jclass cls,jfloat value){
    (void)env;(void)cls;return dw_mobile_axis(value);
}
JNIEXPORT jbyteArray JNICALL Java_org_intrepion_driftwillow_NativeIsland_snapshot(JNIEnv *env,jclass cls,jlong handle){
    (void)cls;
    size_t length=dw_mobile_snapshot((uint64_t)handle,NULL,0);
    if(length==0||length>8192)return NULL;
    uint8_t bytes[8192];
    if(dw_mobile_snapshot((uint64_t)handle,bytes,length)!=length)return NULL;
    jbyteArray result=(*env)->NewByteArray(env,(jsize)length);
    if(result==NULL)return NULL;
    (*env)->SetByteArrayRegion(env,result,0,(jsize)length,(const jbyte *)bytes);
    return (*env)->ExceptionCheck(env)?NULL:result;
}
JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_restore(JNIEnv *env,jclass cls,jlong handle,jbyteArray input){
    (void)cls;
    if(input==NULL)return JNI_FALSE;
    jsize length=(*env)->GetArrayLength(env,input);
    if(length<=0||length>8192)return JNI_FALSE;
    uint8_t bytes[8192];
    (*env)->GetByteArrayRegion(env,input,0,length,(jbyte *)bytes);
    if((*env)->ExceptionCheck(env))return JNI_FALSE;
    return dw_mobile_restore((uint64_t)handle,bytes,(size_t)length)?JNI_TRUE:JNI_FALSE;
}

JNIEXPORT jboolean JNICALL Java_org_intrepion_driftwillow_NativeIsland_inspectBackup(JNIEnv *env,jclass cls,jbyteArray input,jlongArray output){
    (void)cls;if(input==NULL||output==NULL||(*env)->GetArrayLength(env,output)<8)return JNI_FALSE;
    jsize n=(*env)->GetArrayLength(env,input);if(n<=0||n>8192)return JNI_FALSE;
    uint8_t bytes[8192];
    (*env)->GetByteArrayRegion(env,input,0,n,(jbyte *)bytes);
    if((*env)->ExceptionCheck(env))return JNI_FALSE;
    DwMobileBackupV1 r=dw_mobile_inspect_backup(bytes,(size_t)n);
    if(!r.valid)return JNI_FALSE;
    jlong fields[8]={r.valid,r.gameplay_day,r.canonical_bytes,(jlong)r.frame.coins,(jlong)r.frame.tick,r.frame.indoor,r.frame.pockets,r.frame.capacity};
    (*env)->SetLongArrayRegion(env,output,0,8,fields);
    return (*env)->ExceptionCheck(env)?JNI_FALSE:JNI_TRUE;
}
JNIEXPORT jint JNICALL Java_org_intrepion_driftwillow_NativeIsland_restoreReviewed(JNIEnv *env,jclass cls,jlong handle,jbyteArray input,jbyteArray expected){
    (void)cls;if(input==NULL||expected==NULL)return 2;
    jsize n=(*env)->GetArrayLength(env,input),e=(*env)->GetArrayLength(env,expected);
    if(n<=0||n>8192||e<=0||e>8192)return 2;
    uint8_t proposal[8192],baseline[8192];
    (*env)->GetByteArrayRegion(env,input,0,n,(jbyte *)proposal);
    if((*env)->ExceptionCheck(env))return 2;
    (*env)->GetByteArrayRegion(env,expected,0,e,(jbyte *)baseline);
    if((*env)->ExceptionCheck(env))return 2;
    return (jint)dw_mobile_restore_reviewed((uint64_t)handle,proposal,(size_t)n,baseline,(size_t)e);
}
