import Foundation
import DriftwillowMobile

/// Owns exactly one Rust island handle. Native UI code keeps this on its own
/// serial actor; no raw pointer or Swift-side game simulation is retained.
public final class IslandSession {
    private var handle: UInt64

    public init?(seed: UInt32) {
        handle = dw_mobile_create(seed)
        guard handle != 0 else { return nil }
    }

    deinit { _ = close() }

    @discardableResult
    public func close() -> Bool {
        guard handle != 0 else { return false }
        let old = handle
        handle = 0
        return dw_mobile_destroy(old) == 1
    }

    public var frame: DwMobileFrameV1 { dw_mobile_frame(handle) }

    @discardableResult
    public func step(dx: Int32, dz: Int32, running: Bool = false) -> Bool {
        dw_mobile_step(handle, dx, dz, running ? 1 : 0) == 1
    }

    public func tile(x: Int32, z: Int32) -> UInt32? {
        let value = dw_mobile_tile(handle, x, z)
        return value == UInt32.max ? nil : value
    }

    /// Copy the north-up outdoor terrain into caller-owned reusable storage.
    public func fillTiles(_ output: inout [UInt32]) -> Bool {
        guard output.count >= 1024 else { return false }
        return output.withUnsafeMutableBufferPointer { buffer in
            dw_mobile_tiles(handle, buffer.baseAddress, buffer.count) == 1024
        }
    }

    public var contextHint: UInt32? {
        let hint=dw_mobile_hint(handle)
        return hint==UInt32.max ? nil : hint
    }
    @discardableResult public func pickup() -> UInt32? {
        let result=dw_mobile_pickup(handle)
        return result==UInt32.max ? nil : result
    }
    public func fillFriendshipReview(_ output:inout [UInt32])->Bool{
        guard output.count>=5 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_friendship_review(handle,$0.baseAddress,$0.count)==5}
    }
    public func fillToolRing(_ output:inout [UInt32])->Bool{
        guard output.count>=4 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_tool_ring_review(handle,$0.baseAddress,$0.count)==4}
    }
    public func chooseTool(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_choose_tool(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    @discardableResult public func cycleTool(direction:Int32) -> UInt32? {
        let result=dw_mobile_cycle_tool(handle,direction)
        return result==UInt32.max ? nil : result
    }

    public var clock: DwMobileClockV1? {
        let clock=dw_mobile_clock(handle)
        return clock.valid==1 ? clock : nil
    }
    @discardableResult
    public func setClock(year:UInt32,month:UInt32,day:UInt32,hour:UInt32,minute:UInt32)->DwMobileClockV1? {
        let clock=dw_mobile_set_clock(handle,year,month,day,hour,minute)
        return clock.valid==1 ? clock : nil
    }
    @discardableResult
    public func observeLocalClock(_ date:Date=Date(),timeZone:TimeZone = .current)->DwMobileClockV1? {
        var calendar=Calendar(identifier:.gregorian)
        calendar.timeZone=timeZone
        let c=calendar.dateComponents([.year,.month,.day,.hour,.minute],from:date)
        guard let y=c.year.flatMap(UInt32.init(exactly:)),let m=c.month.flatMap(UInt32.init(exactly:)),
              let d=c.day.flatMap(UInt32.init(exactly:)),let h=c.hour.flatMap(UInt32.init(exactly:)),
              let min=c.minute.flatMap(UInt32.init(exactly:)) else {return nil}
        return setClock(year:y,month:m,day:d,hour:h,minute:min)
    }

    public var netAiming: Bool {
        dw_mobile_net_aiming(handle)==1
    }
    public func pressNet()->UInt64? {
        let token=dw_mobile_net_press(handle)
        return token==0 ? nil : token
    }
    @discardableResult public func releaseNet(token:UInt64)->UInt32? {
        let result=dw_mobile_net_release(handle,token)
        return result==UInt32.max ? nil : result
    }
    @discardableResult public func cancelNet()->Bool {
        dw_mobile_net_cancel(handle)==1
    }

    @discardableResult public func toolAction()->DwMobileToolActionV1? {
        let result=dw_mobile_tool_action(handle)
        return result.valid==1 ? result : nil
    }

    @discardableResult public func interact()->DwMobileInteractionV1? {
        let result=dw_mobile_interact(handle)
        return result.valid==1 ? result : nil
    }

    public func fillPockets(_ output:inout [UInt32])->Bool{
        guard output.count>=30 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_pockets(handle,$0.baseAddress,$0.count)==30}
    }
    public func fillSnackReview(_ output:inout [UInt32])->Bool{
        guard output.count>=34 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_snack_review(handle,$0.baseAddress,$0.count)==34}
    }
    public func eatReviewed(index:Int,expected:UInt32,charges:UInt32)->UInt32?{
        guard index>=0 else{return nil}
        let code=dw_mobile_eat_reviewed(handle,index,expected,charges);return code==UInt32.max ? nil:code
    }
    public func activatePocket(index:Int,expected:UInt32)->UInt32? {
        guard index>=0 else{return nil}
        let code=dw_mobile_activate_pocket(handle,index,expected)
        return code==UInt32.max ? nil : code
    }
    public func recipePreview(_ recipe:UInt32)->UInt32? {
        let code=dw_mobile_recipe_preview(handle,recipe)
        return code==UInt32.max ? nil : code
    }
    public func craftRecipe(_ recipe:UInt32)->UInt32? {
        let code=dw_mobile_craft_recipe(handle,recipe)
        return code==UInt32.max ? nil : code
    }
    public func improvementPreview(_ item:UInt32)->UInt32? {
        let code=dw_mobile_improvement_preview(handle,item)
        return code==UInt32.max ? nil : code
    }
    public func purchaseImprovement(_ item:UInt32)->UInt32? {
        let code=dw_mobile_purchase_improvement(handle,item)
        return code==UInt32.max ? nil : code
    }
    public func islandStamps()->UInt32? {
        let code=dw_mobile_island_stamps(handle)
        return code==UInt32.max ? nil : code
    }
    public func landscapeState()->UInt32? {
        let code=dw_mobile_landscape_state(handle)
        return code==UInt32.max ? nil : code
    }
    public func toggleLandscape()->UInt32? {
        let code=dw_mobile_toggle_landscape(handle)
        return code==UInt32.max ? nil : code
    }
    public func selectLandscapeMaterial(_ item:UInt32)->UInt32? {
        let code=dw_mobile_select_landscape_material(handle,item)
        return code==UInt32.max ? nil : code
    }
    public func improvementCost(_ item:UInt32)->UInt32? {
        let code=dw_mobile_improvement_cost(item)
        return code==UInt32.max ? nil : code
    }
    public func fillCareReview(_ output:inout [UInt32])->Bool{
        guard output.count>=8 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_care_review(handle,$0.baseAddress,$0.count)==8}
    }
    public func fillCollectionReview(_ output:inout [UInt32])->Bool{
        guard output.count>=20 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_collection_review(handle,$0.baseAddress,$0.count)==20}
    }
    public func fillMailReview(_ output:inout [UInt32])->Bool{
        guard output.count>=18 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_mail_review(handle,$0.baseAddress,$0.count)==18}
    }
    public func readMail(day:UInt32,kind:UInt32)->UInt32?{
        let r=dw_mobile_read_mail(handle,day,kind);return r==UInt32.max ? nil:r
    }
    public func mailText(_ kind:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:128)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_mail_text(kind,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func fillIslandEvents(_ out:inout [UInt32])->Bool{
        guard out.count>=10 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_island_events(handle,$0.baseAddress,$0.count)==10}
    }
    public func fillWeatherOutlook(_ out:inout [UInt32])->Bool{
        guard out.count>=6 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_weather_outlook(handle,$0.baseAddress,$0.count)==6}
    }
    public func fillIslandReview(_ out:inout [UInt32])->Bool{
        guard out.count>=8 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_island_review(handle,$0.baseAddress,$0.count)==8}
    }
    public func islandReviewText(index:UInt32,part:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:128)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_island_review_text(index,part,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func fillAppearanceReview(_ out:inout [UInt32])->Bool{
        guard out.count>=2 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_appearance_review(handle,$0.baseAddress,$0.count)==2}
    }
    public func changeAppearance(expected:UInt32,desired:UInt32)->UInt32?{
        let r=dw_mobile_appearance_change(handle,expected,desired);return r==UInt32.max ? nil:r
    }
    public func appearancePalette(code:UInt32,index:UInt32)->UInt32?{
        let r=dw_mobile_appearance_palette(code,index);return r==UInt32.max ? nil:r
    }
    public func appearanceText(group:UInt32,index:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:64)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_appearance_text(group,index,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func fillCatchDayReview(_ out:inout [UInt32])->Bool{
        guard out.count>=6 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_catch_day_review(handle,$0.baseAddress,$0.count)==6}
    }
    public func claimCatchDay(day:UInt32)->UInt32?{
        let v=dw_mobile_catch_day_claim(handle,day);return v==UInt32.max ? nil:v
    }
    public func fillTrailReview(_ out:inout [UInt32])->Bool{
        guard out.count>=5 else{return false}
        return out.withUnsafeMutableBufferPointer{dw_mobile_trail_review(handle,$0.baseAddress,$0.count)==5}
    }
    public func stampTrail(day:UInt32,station:UInt32)->UInt32?{
        let v=dw_mobile_trail_stamp(handle,day,station);return v==UInt32.max ? nil:v
    }
    public func trailTile(station:UInt32)->UInt32{dw_mobile_trail_tile(station)}
    public func trailText(station:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:64)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_trail_text(station,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func conversationCode()->UInt32?{
        let v=dw_mobile_conversation_code(handle);return v==UInt32.max ? nil:v
    }
    public func dialogueText(resident:UInt32,code:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:128)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_dialogue_text(resident,code,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func wildlifeMask()->UInt32?{
        let value=dw_mobile_wildlife_mask(handle);return value==UInt32.max ? nil:value
    }
    public func wildlifeText(index:UInt32,part:UInt32)->String?{
        var bytes=[UInt8](repeating:0,count:64)
        let n=bytes.withUnsafeMutableBufferPointer{dw_mobile_wildlife_text(index,part,$0.baseAddress,$0.count)}
        guard n>0,n<=bytes.count else{return nil}
        return String(bytes:bytes.prefix(n),encoding:.utf8)
    }
    public func claimCareReward(day:UInt32)->UInt32?{
        let code=dw_mobile_claim_care_reward(handle,day);return code==UInt32.max ? nil:code
    }
    public func fillFenceReview(_ output:inout [UInt32])->Bool{
        guard output.count>=7 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_fence_review(handle,$0.baseAddress,$0.count)==7}
    }
    public func changeFence(target:UInt32,expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_change_fence(handle,target,expected,desired);return code==UInt32.max ? nil:code
    }
    public func fillRoofReview(_ output:inout [UInt32])->Bool{
        guard output.count>=3 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_roof_review(handle,$0.baseAddress,$0.count)==3}
    }
    public func changeRoofFinish(expected:UInt32,design:UInt32)->UInt32?{
        let code=dw_mobile_change_roof_finish(handle,expected,design);return code==UInt32.max ? nil:code
    }
    public func fillCultivarReview(_ output:inout [UInt32])->Bool{
        guard output.count>=5 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_cultivar_review(handle,$0.baseAddress,$0.count)==5}
    }
    public func plantCultivar(x:UInt32,z:UInt32,design:UInt32)->UInt32?{
        let code=dw_mobile_plant_cultivar(handle,x,z,design);return code==UInt32.max ? nil:code
    }
    public func fillMarketReview(_ output:inout [UInt64])->Bool{
        guard output.count>=9 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_market_review(handle,$0.baseAddress,$0.count)==9}
    }
    public func marketTrade(slot:UInt32,price:UInt32,held:UInt32,balance:UInt64,count:UInt32)->UInt32?{
        let code=dw_mobile_market_trade(handle,slot,price,held,balance,count);return code==UInt32.max ? nil:code
    }
    public func saleQuote(_ kind:UInt32)->UInt32? {
        let code=dw_mobile_sale_quote(handle, kind)
        return code==UInt32.max ? nil : code
    }
    public func sellReviewed(_ kind:UInt32, _ expected:UInt32)->UInt32? {
        let code=dw_mobile_sell_reviewed(handle, kind, expected)
        return code==UInt32.max ? nil : code
    }
    public func donationPreview(_ item:UInt32)->UInt32? {
        let code=dw_mobile_donation_preview(handle, item)
        return code==UInt32.max ? nil : code
    }
    public func donate(_ item:UInt32)->UInt32? {
        let code=dw_mobile_donate(handle, item)
        return code==UInt32.max ? nil : code
    }
    public func milestoneState()->UInt32? {
        let code=dw_mobile_milestone_state(handle)
        return code==UInt32.max ? nil : code
    }
    public func milestoneProgress(_ item:UInt32)->UInt32? {
        let code=dw_mobile_milestone_progress(handle, item)
        return code==UInt32.max ? nil : code
    }
    public func claimMilestone(_ item:UInt32)->UInt32? {
        let code=dw_mobile_claim_milestone(handle, item)
        return code==UInt32.max ? nil : code
    }
    public func residentReview()->DwMobileResidentV1? {
        let review=dw_mobile_resident_review(handle)
        return review.valid==1 ? review : nil
    }
    public func giftReviewed(who:UInt32,day:UInt32,item:UInt32)->UInt32? {
        let code=dw_mobile_gift_reviewed(handle,who,day,item)
        return code==UInt32.max ? nil : code
    }
    public func errandReviewed(day:UInt32,status:UInt32,kind:UInt32)->UInt32? {
        let code=dw_mobile_errand_reviewed(handle,day,status,kind)
        return code==UInt32.max ? nil : code
    }
    public func fillStorageReview(_ output:inout [UInt32])->Bool {
        guard output.count>=24 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_storage_review(handle,$0.baseAddress,$0.count)==24}
    }
    public static let storageKinds:[UInt32]=[1,2,6,8,4,5,10,12,13,16,18]
    public static func storageExpectation(_ fields:[UInt32],index:Int)->UInt64? {
        guard fields.count>=24,(0...10).contains(index) else{return nil}
        return UInt64(fields[2+index]&65535)|(UInt64(fields[13+index]&65535)<<16)|(UInt64(fields[1])<<32)
    }
    public func fillStorageReviewV4(_ output:inout [UInt32])->Bool{
        guard output.count>=51 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_storage_review_v4(handle,$0.baseAddress,$0.count)==51}
    }
    public func fillStorageReviewV3(_ output:inout [UInt32])->Bool{
        guard output.count>=27 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_storage_review_v3(handle,$0.baseAddress,$0.count)==27}
    }
    public func fillStorageReviewV2(_ output:inout [UInt32])->Bool {
        guard output.count>=26 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_storage_review_v2(handle,$0.baseAddress,$0.count)==26}
    }
    public static let storageKindsV2:[UInt32]=[1,2,6,8,4,5,10,12,13,16,18,20]
    public static func storageExpectationV2(_ fields:[UInt32],index:Int)->UInt64? {
        guard fields.count>=26,(0...11).contains(index) else{return nil}
        return UInt64(fields[2+index]&65535)|(UInt64(fields[14+index]&65535)<<16)|(UInt64(fields[1])<<32)
    }
    public func storagePreview(kind:UInt32,count:UInt32,deposit:Bool)->UInt32? {
        let code=dw_mobile_storage_preview(handle,kind,count,deposit ? 1:0)
        return code==UInt32.max ? nil : code
    }
    public func storageTransferReviewed(kind:UInt32,count:UInt32,deposit:Bool,expected:UInt64)->UInt32? {
        let code=dw_mobile_storage_transfer_reviewed(handle,kind,count,deposit ? 1:0,expected)
        return code==UInt32.max ? nil : code
    }
    public func styleReview()->DwMobileStyleV1?{
        let review=dw_mobile_style_review(handle)
        return review.valid==1 ? review : nil
    }
    public func changeStyle(kind:UInt32,expected:UInt32)->UInt32?{
        let code=dw_mobile_change_style(handle,kind,expected)
        return code==UInt32.max ? nil : code
    }
    public func fillAtlasReview(_ output:inout [UInt32])->Bool{
        guard output.count>=1030 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_atlas_review(handle,$0.baseAddress,$0.count)==1030}
    }
    public func fillNatureReview(_ output:inout [UInt32])->Bool{
        guard output.count>=28 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_nature_review(handle,$0.baseAddress,$0.count)==28}
    }
    public func rugStyle()->UInt32?{
        let rug=dw_mobile_rug_style(handle);return rug==UInt32.max ? nil:rug
    }
    public func changeRug(expected:UInt32,design:UInt32)->UInt32?{
        let result=dw_mobile_change_rug(handle,expected,design);return result==UInt32.max ? nil:result
    }
    public func fillRugPose(_ output:inout [UInt32])->Bool{
        guard output.count>=7 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_rug_pose_review(handle,$0.baseAddress,$0.count)==7}
    }
    public func adjustRugPose(candidate:UInt32,dx:Int32,dz:Int32,rotate:Bool)->UInt32?{
        let code=dw_mobile_adjust_rug_pose(handle,candidate,dx,dz,rotate ? 1:0);return code==UInt32.max ? nil:code
    }
    public func previewRugPose(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_preview_rug_pose(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func changeRugPose(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_change_rug_pose(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func fillSeatReview(_ output:inout [UInt32])->Bool{
        guard output.count>=9 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_seat_review(handle,$0.baseAddress,$0.count)==9}
    }
    public func previewSeat(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_preview_seat(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func changeSeat(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_change_seat(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func fillTableReview(_ output:inout [UInt32])->Bool{
        guard output.count>=7 else{return false}
        return output.withUnsafeMutableBufferPointer{dw_mobile_table_review(handle,$0.baseAddress,$0.count)==7}
    }
    public func previewTable(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_preview_table(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func changeTable(expected:UInt32,desired:UInt32)->UInt32?{
        let code=dw_mobile_change_table(handle,expected,desired);return code==UInt32.max ? nil:code
    }
    public func camera(view:UInt32,width:UInt32,height:UInt32)->DwMobileCameraV1? {
        let f=dw_mobile_camera(handle,view,width,height)
        return f.valid==1 ? f : nil
    }
    /// Caller can upload the immutable pinned vertex bytes once, then only update camera uniforms.
    public func prepareGeometry()->DwMobileGeometryV1? {
        let geometry=dw_mobile_prepare_geometry(handle)
        return geometry.token==0 ? nil : geometry
    }
    public func fillGeometry(token:UInt64,kind:UInt32,output:inout Data)->Bool{
        let required=dw_mobile_geometry_copy(handle,token,kind,nil,0)
        guard required>0,output.count>=required else{return false}
        return output.withUnsafeMutableBytes{buffer in
            dw_mobile_geometry_copy(handle,token,kind,buffer.bindMemory(to:UInt8.self).baseAddress,buffer.count)==required
        }
    }
    /// Feed a monotonic elapsed interval; the Rust driver caps long frames at six ticks.
    public func drive(elapsedNanoseconds:UInt64,dx:Int32,dz:Int32,running:Bool=false)->UInt32? {
        let count=dw_mobile_drive(handle,elapsedNanoseconds,dx,dz,running ? 1 : 0)
        return count==UInt32.max ? nil : count
    }
    /// Pause, focus loss, disconnection, or timestamp rebasing must discard partial progress and held net.
    public func resetDriver()->Bool { dw_mobile_reset_driver(handle)==1 }
    /// Upload only the nonzero changed bits; an unchanged token needs no vertex copy.
    public func refreshGeometry()->DwMobileGeometryRefreshV1?{
        let result=dw_mobile_refresh_geometry(handle)
        return result.geometry.token==0 ? nil : result
    }
    public func controls(mask:UInt32)->DwMobileControlsV1?{
        let result=dw_mobile_controls(handle,mask)
        return result.valid==1 ? result : nil
    }
    public func setControlProfile(_ profile:UInt32)->Bool{dw_mobile_controls_profile(handle,profile)==1}
    public static func axis(_ value:Float)->Int32{dw_mobile_axis(value)}
    public func snapshot() -> Data? {
        let length = dw_mobile_snapshot(handle, nil, 0)
        guard length > 0, length <= 8192 else { return nil }
        var data = Data(count: length)
        let copied = data.withUnsafeMutableBytes { raw in
            dw_mobile_snapshot(handle, raw.bindMemory(to: UInt8.self).baseAddress, length)
        }
        return copied == length ? data : nil
    }

    @discardableResult
    public func inspectBackup(_ data:Data)->DwMobileBackupV1?{
        let r=data.withUnsafeBytes{dw_mobile_inspect_backup($0.bindMemory(to:UInt8.self).baseAddress,data.count)}
        return r.valid==1 ? r : nil
    }
    public func restoreReviewed(_ data:Data,expected:Data)->UInt32{
        data.withUnsafeBytes{proposal in expected.withUnsafeBytes{baseline in
            dw_mobile_restore_reviewed(handle,proposal.bindMemory(to:UInt8.self).baseAddress,data.count,baseline.bindMemory(to:UInt8.self).baseAddress,expected.count)
        }}
    }
    public func restore(_ data: Data) -> Bool {
        guard !data.isEmpty, data.count <= 8192 else { return false }
        return data.withUnsafeBytes { raw in
            dw_mobile_restore(handle, raw.bindMemory(to: UInt8.self).baseAddress, data.count) == 1
        }
    }
}
