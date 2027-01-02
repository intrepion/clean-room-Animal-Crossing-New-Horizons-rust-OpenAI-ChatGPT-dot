import Foundation
@preconcurrency import MetalKit
@preconcurrency import GameController
import SwiftUI
import DriftwillowMobile

/// Main-actor owner of native render buffers and the independent Rust island.
@MainActor
final class IslandModel:ObservableObject {
    @Published var status="Driftwillow"
    @Published var pocketItems:[UInt32] = []
    @Published var pocketMenu:NativeSnackPocketMenu?
    @Published var showPockets=false
    @Published var showToolRing=false
    @Published var toolRingMenu:NativeToolRingMenu?
    @Published var paused=false
    @Published var utility:IslandUtility?
    @Published var rugPoseMenu:NativeRugPoseMenu?
    @Published var tablePoseMenu:NativeTablePoseMenu?
    @Published var seatPoseMenu:NativeSeatPoseMenu?
    @Published var marketMenu:NativeMarketMenu?
    @Published var cultivarMenu:NativeCultivarMenu?
    @Published var roofMenu:NativeRoofMenu?
    @Published var careMenu:NativeCareMenu?
    @Published var natureMenu:NativeNatureMenu?
    @Published var mailMenu:NativeMailMenu?
    @Published var trailMenu:NativeTrailMenu?
    @Published var catchDayMenu:NativeCatchDayMenu?
    @Published var appearanceMenu:NativeAppearanceMenu?
    @Published var flourishingMenu:NativeFlourishingMenu?
    @Published var fenceMenu:NativeFenceMenu?
    @Published var atlasSnapshot:NativeAtlasSnapshot?
    @Published var natureGuide:NativeFieldGuide?
    @Published var choices:[NativeMenuChoice]=[]
    @Published var neighborMenu:NativeNeighborMenu?
    @Published var chestMenu:NativeChestMenu?
    @Published var backupMenu=false
    @Published var backupReview:NativeImportReview?
    @Published var showingImportReview=false
    private var backupCounter:UInt64=0
    private var backupRequest:UInt64?
    @Published var hud="Coins 0 • Pockets 0/20"
    private var modal:Bool{showPockets || showToolRing || utility != nil || backupMenu || showingImportReview}

    private(set) var island=IslandSession(seed:42)
    private var damagedSave=false
    private var touchMask:UInt32=0
    private var padMask:UInt32=0
    private var padIdentity:ObjectIdentifier?
    private var padNeedsNeutral=true
    private var padX:Int32=0
    private var padZ:Int32=0
    private var x:Int32=0
    private var z:Int32=0
    private var running=false
    private var view:UInt32=0
    private var lastTime:UInt64=0
    private var previousMinute:DateComponents?
    private var lastCivilCheck:UInt64=0
    private var lastHint:UInt32?
    private var lastHud:(UInt64,UInt32,UInt32,UInt32,UInt32)?
    private var mailFields=[UInt32](repeating:0,count:18)
    private var unreadMail:UInt32=0
    private var saveURL:URL? {
        let root=FileManager.default.urls(for:.applicationSupportDirectory,in:.userDomainMask).first
        return root?.appendingPathComponent("Driftwillow/island.hex")
    }
    private var recoveryURL:URL?{saveURL?.deletingLastPathComponent().appendingPathComponent("previous-island.hex")}
    weak var renderer:IslandMetalRenderer?
    init(){
        if let file=saveURL,FileManager.default.fileExists(atPath:file.path){
            guard let bytes=NativeBackup.read(file),island?.restore(bytes)==true else{
                damagedSave=true;status="Existing save unreadable; retained.";return
            }
        }
        _=island?.resetDriver()
        _=island?.controls(mask:0)
    }
    private func writeAtomic(_ data:Data,to url:URL)->Bool{
        guard (1...NativeBackup.limit).contains(data.count) else{return false}
        do {
            try FileManager.default.createDirectory(at:url.deletingLastPathComponent(),withIntermediateDirectories:true)
            try data.write(to:url,options:.atomic)
            return NativeBackup.read(url)==data
        }catch{return false}
    }
    func save(){
        guard !damagedSave,let url=saveURL,let data=island?.snapshot() else{return}
        if !writeAtomic(data,to:url){status="Save failed; earlier island retained."}
    }
    func openBackup(){
        guard !modal else{return}
        resetInput();backupMenu=true
    }
    func prepareExport()->Data?{
        backupMenu=false;paused=true;acceptNeutral()
        return island?.snapshot()
    }
    func beginBackupImport()->UInt64{
        backupCounter &+= 1
        let token=backupCounter
        backupRequest=token;backupMenu=false;paused=true;acceptNeutral()
        return token
    }
    func cancelBackup(_ token:UInt64){
        if backupRequest==token{backupRequest=nil;backupReview=nil;showingImportReview=false;status="Backup canceled. Island unchanged."}
    }
    func reviewRecovery(){
        let token=beginBackupImport()
        let bytes=recoveryURL.flatMap(NativeBackup.read)
        reviewBackup(bytes,token:token)
    }
    func reviewBackup(_ bytes:Data?,token:UInt64){
        guard backupRequest==token else{return}
        guard !damagedSave else{
            cancelBackup(token);status="Existing damaged save preserved. Import is blocked until it is recovered separately.";return
        }
        guard let bytes,let island,let review=island.inspectBackup(bytes),let baseline=island.snapshot() else{
            cancelBackup(token);status="Invalid or unsupported backup. Island unchanged.";return
        }
        paused=true;acceptNeutral()
        backupReview=NativeImportReview(token:token,proposal:bytes,baseline:baseline,description:NativeBackup.description(day:review.gameplay_day,coins:review.frame.coins,pockets:review.frame.pockets,capacity:review.frame.capacity))
        showingImportReview=true
    }
    func commitBackup(_ review:NativeImportReview){
        guard backupRequest==review.token,!damagedSave,let island,let recovery=recoveryURL,let url=saveURL else{return}
        defer{backupRequest=nil;backupReview=nil;showingImportReview=false;acceptNeutral();renderer?.requestVisual()}
        guard island.snapshot()==review.baseline else{status="Island changed while reviewing. Reopen Backup.";return}
        guard writeAtomic(review.baseline,to:recovery) else{status="Could not preserve the previous island. Import canceled.";return}
        guard island.restoreReviewed(review.proposal,expected:review.baseline)==1 else{status="Backup not applied. Island unchanged.";return}
        if let bytes=island.snapshot(),writeAtomic(bytes,to:url){
            status="Island imported. Previous island retained in Backup."
        }else{
            _=island.restore(review.baseline)
            _=writeAtomic(review.baseline,to:url)
            status="Could not save imported island. Previous island restored; recovery copy retained."
        }
        previousMinute=nil;lastCivilCheck=0;lastHud=nil
    }
    func resetInput(){
        touchMask=0;padMask=0;x=0;z=0;padX=0;padZ=0;running=false;lastTime=0;lastCivilCheck=0;padNeedsNeutral=true;_=island?.resetDriver()
    }
    func acceptNeutral(){resetInput();_=island?.controls(mask:0)}
    func focusLost(){resetInput();showPockets=false;showToolRing=false;toolRingMenu=nil;utility=nil;neighborMenu=nil;chestMenu=nil;rugPoseMenu=nil;tablePoseMenu=nil;atlasSnapshot=nil;natureGuide=nil;seatPoseMenu=nil;marketMenu=nil;cultivarMenu=nil;roofMenu=nil;careMenu=nil;fenceMenu=nil;natureMenu=nil;mailMenu=nil;trailMenu=nil;catchDayMenu=nil;appearanceMenu=nil;flourishingMenu=nil;backupMenu=false;if showingImportReview{backupRequest=nil;backupReview=nil;showingImportReview=false};paused=true;status="Paused. Press Pause to resume.";save()}
    func motion(_ dx:Int32,_ dz:Int32){x=dx;z=dz}
    func press(_ bit:UInt32,_ pressed:Bool){
        touchMask=pressed ? touchMask|bit : touchMask & ~bit
        submitButtons()
    }
    func setProfile(_ profile:UInt32){if island?.setControlProfile(profile)==true{resetInput()}}
    private func submitButtons(){
        let mask=touchMask|padMask
        guard !modal,let feedback=island?.controls(mask:paused ? mask&128 : mask) else{return}
        if feedback.pause != 0 {paused.toggle();resetInput();status=paused ? "Paused" : "Island resumed"}
        if !paused {
            running=feedback.running != 0
            if feedback.pockets != 0 {
                if let island,let menu=NativeSnackPocketMenu.read(island){pocketMenu=menu;pocketItems=menu.slots;showPockets=true;resetInput()}
            }
            if feedback.camera != 0 {view=(view+1)%3}
            if feedback.action_valid != 0 {
                status=feedback.action_tool != 0 && feedback.action_kind==1 && feedback.action_code==7 ? "Caught a copperwake!" : "Interacted with the island."
                if feedback.action_tool != 0 && feedback.action_kind==3{
                    switch feedback.action_code{
                    case 13:status="Lifted the adult sunpear tree. One landscaping charge used."
                    case 14:status="Enjoy a sunpear snack before moving this tree."
                    case 15:status="Let the tree rest before moving."
                    default:break
                    }
                }
                if feedback.action_tool==0 && (feedback.action_kind==7 || feedback.action_kind==8) && feedback.action_code != 0,
                   let island,let menu=IslandMenus.neighbor(island){
                    neighborMenu=menu;choices=menu.choices;utility = .neighbor;resetInput()
                }else if feedback.action_tool==0 && feedback.action_kind==4 && feedback.action_code==5,
                   let island,let menu=NativeNatureMenu.read(island){
                    natureMenu=menu;choices=[];utility = .nature;resetInput()
                }else if feedback.action_tool==0 && feedback.action_kind==4 && feedback.action_code==6,
                   let island,let menu=IslandMenus.chest(island){
                    chestMenu=menu;choices=[];utility = .chest;resetInput()
                }
            }
            if feedback.pickup_valid != 0 {
                status=feedback.pickup==0 ? "Nothing within reach." : feedback.pickup==2 ? "Your pockets are full." : "Collected an item."
            }
            if feedback.catch_valid != 0 {
                status=feedback.catch_code==1 ? "Caught a cedarwing!" : feedback.catch_code==4 ? "Caught an amber lantern moth!" : "The net missed."
            }
        }
        renderer?.requestVisual()
    }
    func eatPocket(_ choice:NativeSnackPocketChoice,charges:UInt32){
        guard showPockets,choice.eat else{return}
        let result=island?.eatReviewed(index:choice.index,expected:choice.expected,charges:charges) ?? 0
        switch result{
        case 1:status="Enjoyed a sunpear! One landscaping charge earned."
        case 3:status="You already have three landscaping charges."
        default:status="Pocket selection changed. Reopen to review."
        }
        showPockets=false;acceptNeutral();renderer?.requestVisual()
    }
    func selectPocket(_ index:Int){
        guard pocketItems.indices.contains(index) else{return}
        let expected=pocketItems[index]
        let result=island?.activatePocket(index:index,expected:expected) ?? 0
        if expected&65535==20{
            switch result{
            case 1:status="Released the copperwake."
            case 2:status="Face water at the shore to release."
            case 3:status="No retained copperwake."
            default:status="Pocket selection changed or is unavailable."
            }
        }else{
            status=result==1 ? "Pocket item used." : "Pocket selection changed or is unavailable."
        }
        showPockets=false;acceptNeutral();renderer?.requestVisual()
    }
    func openAtlas(){
        guard !paused,!modal,let island,let snapshot=NativeAtlasSnapshot.read(island) else{return}
        atlasSnapshot=snapshot;utility = .atlas;resetInput()
    }
    func openToolRing(){
        guard !paused,!modal,let island,let menu=NativeToolRingMenu.read(island) else{return}
        toolRingMenu=menu;showToolRing=true;resetInput()
    }
    func chooseRingTool(_ menu:NativeToolRingMenu,desired:UInt32){
        guard !paused,showToolRing,let island,menu.options.contains(where:{$0.id==desired&&$0.owned}) else{return}
        let code=island.chooseTool(expected:menu.expected,desired:desired) ?? 0
        switch code{
        case 1,2:
            let names=["Tools stowed.","Twig rod equipped.","Watering can equipped.","Twig shovel equipped.","Twig net equipped.","Stone axe equipped."]
            status=desired<UInt32(names.count) ? names[Int(desired)]:"Tool unavailable."
        case 3:status="Craft this tool first."
        case 4:status="Tool selection changed. Review again."
        default:status="Choose tools outdoors."
        }
        showToolRing=false;toolRingMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func openUtility(_ selected:IslandUtility){
        guard !paused,!modal,let island else{return}
        if selected == .flourishing{
            guard let menu=NativeFlourishingMenu.read(island) else{return}
            flourishingMenu=menu;choices=[];utility = .flourishing;resetInput();return
        }
        if selected == .appearance {
            guard let menu=NativeAppearanceMenu.read(island) else{return}
            appearanceMenu=menu;choices=[];utility = .appearance;resetInput();return
        }
        if selected == .catchDay{
            _=island.observeLocalClock();guard let menu=NativeCatchDayMenu.read(island) else{return}
            catchDayMenu=menu;choices=[];utility = .catchDay;resetInput();return
        }
        if selected == .trail {
            _=island.observeLocalClock()
            guard let menu=NativeTrailMenu.read(island) else{return}
            trailMenu=menu;choices=[];utility = .trail;resetInput();return
        }
        if selected == .mail {
            _=island.observeLocalClock()
            guard let menu=NativeMailMenu.read(island),menu.available else{status="Face the cottage counter to check island mail.";return}
            mailMenu=menu;unreadMail=menu.unread;choices=[];utility = .mail;resetInput();return
        }
        if selected == .nature {
            _=island.observeLocalClock()
            guard let nature=NativeNatureMenu.read(island) else{return}
            natureMenu=nature;choices=[];utility = .nature;resetInput();return
        }
        if selected == .fence {
            guard let fence=NativeFenceMenu.read(island) else{status="Buy a fence kit and face outdoor grass with hands free.";return}
            fenceMenu=fence;utility = .fence;resetInput();return
        }
        if selected == .care {
            guard let care=NativeCareMenu.read(island) else{return}
            careMenu=care;utility = .care;resetInput();return
        }
        if selected == .roof {
            guard let roof=NativeRoofMenu.read(island) else{status="Face your expanded cottage to change the roof finish.";return}
            roofMenu=roof;utility = .roof;resetInput();return
        }
        if selected == .seeds {
            guard let seeds=NativeCultivarMenu.read(island) else{status="Face an empty garden bed with hands free.";return}
            cultivarMenu=seeds;utility = .seeds;resetInput();return
        }
        if selected == .market {
            guard let market=NativeMarketMenu.read(island) else{return}
            marketMenu=market;choices=[];utility = .market;resetInput();return
        }
        if selected == .improvements,let rows=IslandMenus.style(island){rugPoseMenu=NativeRugPoseMenu.read(island);tablePoseMenu=NativeTablePoseMenu.read(island);seatPoseMenu=NativeSeatPoseMenu.read(island);choices=rows;utility = .style;resetInput();return}
        guard let rows=IslandMenus.choices(selected,island) else{
            status=selected == .trade ? "Face the cottage counter to sell or donate finds." : selected == .landscape ? "Purchase a landscape permit first." : "Menu unavailable."
            return
        }
        natureGuide=selected == .milestones ? NativeFieldGuide.read(island):nil
        choices=rows;utility=selected;resetInput()
    }
    func commitUtility(_ id:UInt32){
        guard !paused,let selected=utility,let island,let choice=choices.first(where:{$0.id==id && $0.ready}) else{return}
        switch selected{
        case .style:
            let result:UInt32=id==3 ? (island.changeRug(expected:choice.expected,design:choice.expected%3+1) ?? 0) : (island.changeStyle(kind:id,expected:choice.expected) ?? 0)
            if result==1{
                let updated=IslandMenus.style(island)?.first{$0.id==id}
                status=updated.map{$0.title+": "+$0.detail} ?? "Cottage style changed."
            }else{status=id==3 ? IslandMenus.rugStatus(result):IslandMenus.styleStatus(result)}
        case .chest,.market,.seeds,.roof,.care,.fence,.nature,.mail,.trail,.appearance,.flourishing,.catchDay:return
        case .atlas:return
        case .neighbor:
            guard let menu=neighborMenu else{return}
            if id==100{
                let result=island.errandReviewed(day:menu.day,status:menu.errand,kind:menu.kind) ?? 0
                if result==1{save()}
                status=result==1 ? (menu.errand==1 ? "Errand accepted. Return with the requested item." : "Delivered! Earned "+String(menu.reward)+" coins.") : result==3 ? "You don't have the requested item." : "The errand changed. Speak to Mira again."
            }else{
                let result=island.giftReviewed(who:menu.who,day:menu.day,item:id) ?? 0
                if result==1{save()}
                status=result==1 ? menu.name+" accepted your gift." : IslandMenus.giftStatus(result)
            }
        case .workbench:
            let result=island.craftRecipe(id) ?? 0
            status=result==1 ? "Crafted a new tool." : "Unable to craft: conditions changed."
        case .improvements:
            let result=island.purchaseImprovement(id) ?? 0
            if result==1{save()}
            status=result==1 ? IslandMenus.improvementLabel(id)+" unlocked." : IslandMenus.improvementStatus(id,result)
        case .trade:
            if id>=100{
                let result=island.donate(id-100) ?? 0
                status=result==1 ? "One specimen donated to the island collection." : IslandMenus.donationStatus(result)
            }else{
                let result=island.sellReviewed(id,choice.quote) ?? 0
                status=result==1 ? "Sale complete. Earned "+String(choice.quote)+" coins." : IslandMenus.saleStatus(result)
            }
        case .milestones:
            let result=island.claimMilestone(id) ?? 0
            status=result==1 ? "Island stamp earned: "+IslandMenus.milestoneNames[Int(id)]+"." : result==2 ? "That stamp is already claimed." : "This milestone is still in progress."
        case .landscape:
            if id==0{
                let result=island.toggleLandscape()
                status=result==1 ? "Landscape mode enabled." : result==2 ? "Landscape mode disabled." : "Landscape mode is unavailable here."
            }else{
                status=island.selectLandscapeMaterial(id)==1 ? "Path material selected." : "Enable landscaping first."
            }
        }
        utility=nil;neighborMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitFence(_ menu:NativeFenceMenu,_ design:UInt32){
        guard !paused,utility == .fence,let island,menu.canApply(design) else{return}
        let result=island.changeFence(target:menu.target,expected:menu.expected,desired:design) ?? 0
        switch result{case 1:status="Cedar fence placed.";case 2:status="Cedar fence lifted to stock.";case 3:status="Tile blocked.";case 4:status="No free segments.";case 5:status="Target changed. Review again.";case 6:status="Would disconnect reachable land.";default:status="Fence unavailable."}
        utility=nil;fenceMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func changeAppearance(_ menu:NativeAppearanceMenu,desired:UInt32){
        guard !paused,utility == .appearance,let island,menu.available else{return}
        let result=island.changeAppearance(expected:menu.code,desired:desired) ?? 0
        switch result{
        case 1:status="Explorer appearance updated.";save()
        case 2:status="Visit home to change appearance."
        case 3:status="Invalid appearance."
        case 4:status="Appearance changed. Review again."
        case 5:status="Already selected."
        default:status="Appearance unavailable."
        }
        utility=nil;appearanceMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func claimCatchDay(_ menu:NativeCatchDayMenu){
        guard !paused,utility == .catchDay,let island,menu.canClaim else{return}
        _=island.observeLocalClock()
        let result=island.claimCatchDay(day:menu.day) ?? 0
        switch result{
        case 1:status="120 island coins and a pennant earned!";save()
        case 2:status="Land three fish first."
        case 3:status="Already claimed."
        case 4:status="Review changed. Return to the pier."
        default:status="Catch Day is closed."
        }
        catchDayMenu=NativeCatchDayMenu.read(island);renderer?.requestVisual()
    }
    func stampTrail(_ menu:NativeTrailMenu){
        guard !paused,utility == .trail,let island,menu.canStamp else{return}
        _=island.observeLocalClock()
        let result=island.stampTrail(day:menu.day,station:menu.station) ?? 0
        switch result{
        case 1:status="Shore stamped.";save()
        case 2:status="Trail complete! Seasonal keepsake recorded.";save()
        case 3:status="Already stamped."
        case 4:status="Trail or station changed. Review again."
        default:status="Trail closed."
        }
        trailMenu=NativeTrailMenu.read(island)
        renderer?.requestVisual()
    }
    func markMailRead(_ card:NativeMailCard){
        guard !paused,utility == .mail,let island,!card.read else{return}
        _=island.observeLocalClock()
        let result=island.readMail(day:card.day,kind:card.kind) ?? 0
        switch result{
        case 1:status="Postcard marked as read.";save()
        case 2:status="Face the cottage counter."
        case 3:status="The postcard changed. Review again."
        case 4:status="Already read."
        default:status="Mail unavailable."
        }
        if let updated=NativeMailMenu.read(island),updated.available{mailMenu=updated;unreadMail=updated.unread}
        else{mailMenu=nil;utility=nil;acceptNeutral()}
        renderer?.requestVisual()
    }
    func commitCare(_ menu:NativeCareMenu){
        guard !paused,utility == .care,let island,menu.ready else{return}
        let result=island.claimCareReward(day:menu.day) ?? 0
        switch result{case 1:status="Daily island care: 40 coins earned.";case 3:status="Today’s reward already claimed.";case 4:status="The island day changed. Review again.";default:status="Finish today’s three goals first."}
        utility=nil;careMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitRoof(_ menu:NativeRoofMenu,_ design:UInt32){
        guard !paused,utility == .roof,let island,menu.canApply(design) else{return}
        let result=island.changeRoofFinish(expected:menu.expected,design:design) ?? 0
        switch result{case 1:status=NativeRoofMenu.names[Int(design)]+" cottage roof applied.";case 3:status="Roof changed. Review again.";default:status="Roof finish unavailable."}
        utility=nil;roofMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitCultivar(_ menu:NativeCultivarMenu,_ design:UInt32){
        guard !paused,utility == .seeds,let island else{return}
        let result=island.plantCultivar(x:menu.x,z:menu.z,design:design) ?? 0
        switch result{case 1:status=NativeCultivarMenu.names[Int(design)]+" dawnbell planted. Water the sprout.";case 4:status="Discover this hybrid first.";case 5:status="Garden target changed. Reopen seed selection.";default:status="Seed planting unavailable."}
        if result==1{save()}
        utility=nil;cultivarMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitMarket(_ menu:NativeMarketMenu,_ count:UInt32){
        guard !paused,utility == .market,let island else{return}
        let result=island.marketTrade(slot:menu.slot,price:menu.price,held:menu.held,balance:menu.balance,count:count) ?? 0
        switch result{case 1:status=(menu.side==1 ? "Purchased ":"Sold ")+String(count)+" saltroot baskets.";case 2:status="Quantity unavailable.";case 3:status="Quote changed. Review again; nothing traded.";default:status="Market closed."}
        utility=nil;marketMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitSeatArrangement(_ menu:NativeSeatPoseMenu,_ candidate:UInt32){
        guard !paused,utility == .style,let island else{return}
        let result=island.changeSeat(expected:menu.expected,desired:candidate) ?? 0
        switch result{case 1:status=candidate==1 ? "Window seat stowed.":"Window seat arrangement saved.";case 2:status="Footprint blocks access.";case 3:status="Arrangement changed. Reopen to review.";default:status="Window seat arrangement unavailable."}
        utility=nil;seatPoseMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitTableArrangement(_ menu:NativeTablePoseMenu,_ candidate:UInt32){
        guard !paused,utility == .style,let island else{return}
        let result=island.changeTable(expected:menu.expected,desired:candidate) ?? 0
        switch result{case 1:status=candidate==1 ? "Side table stowed.":"Side table arrangement saved.";case 2:status="Position blocks access.";case 3:status="Arrangement changed. Reopen to review.";default:status="Side table arrangement unavailable."}
        utility=nil;tablePoseMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitRugArrangement(_ menu:NativeRugPoseMenu,_ candidate:UInt32){
        guard !paused,utility == .style,let island else{return}
        let code=island.changeRugPose(expected:menu.expected,desired:candidate) ?? 0
        switch code {
        case 1:status=candidate==1 ? "Rug stowed.":"Rug arrangement saved."
        case 2:status="Rug does not fit."
        case 3:status="Arrangement changed. Reopen to review."
        default:status="Rug arrangement unavailable."
        }
        utility=nil;rugPoseMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    func commitChest(_ row:NativeChestRow,_ count:Int,_ deposit:Bool){
        guard !paused,utility == .chest,let island,(1...100).contains(count) else{return}
        let result=island.storageTransferReviewed(kind:row.id,count:UInt32(count),deposit:deposit,expected:row.expected) ?? 0
        status=result==1 ? (deposit ? "Stored " : "Withdrew ")+String(count)+" × "+row.name+"." : IslandMenus.storageStatus(result)
        utility=nil;chestMenu=nil;acceptNeutral();renderer?.requestVisual()
    }
    /// Standard physical gamepad positions use the same Rust edge/neutral policy as desktop.
    private func pollController(){
        let controller=GCController.current
        let identity=controller.map(ObjectIdentifier.init)
        if identity != padIdentity {padIdentity=identity;resetInput()}
        guard let pad=controller?.extendedGamepad else {
            if padMask != 0 || padX != 0 || padZ != 0 {resetInput()}
            return
        }
        let mx=IslandSession.axis(pad.leftThumbstick.xAxis.value)
        let mz=IslandSession.axis(-pad.leftThumbstick.yAxis.value)
        var physical:UInt32=0
        if pad.buttonA.isPressed {physical|=1}
        if pad.buttonB.isPressed {physical|=2}
        if pad.buttonX.isPressed {physical|=4}
        if pad.buttonY.isPressed {physical|=8}
        if pad.dpad.left.isPressed {physical|=16}
        if pad.dpad.right.isPressed {physical|=32}
        if pad.dpad.down.isPressed {physical|=256}
        if abs(pad.rightThumbstick.yAxis.value)>0.65 {physical|=64}
        if pad.buttonMenu.isPressed {physical|=128}
        if padNeedsNeutral {
            if physical==0 && mx==0 && mz==0 {padNeedsNeutral=false}
            return
        }
        padX=mx;padZ=mz
        if physical&256 != 0 && padMask&256 == 0 && !modal && !paused {openToolRing();return}
        if padMask != physical {padMask=physical;submitButtons()}
    }
    func advance(now:UInt64){
        guard let island else{return}
        pollController()
        if lastCivilCheck==0 || now<lastCivilCheck || now-lastCivilCheck>=1_000_000_000{
            let current=Calendar.current.dateComponents([.year,.month,.day,.hour,.minute],from:Date())
            if current != previousMinute{
                if island.observeLocalClock() != nil {
                    previousMinute=current
                    if island.fillMailReview(&mailFields){unreadMail=mailFields[2]}
                    if utility == .mail{mailMenu=NativeMailMenu.read(island)}
                    if utility == .trail{trailMenu=NativeTrailMenu.read(island)}
                    if utility == .catchDay{catchDayMenu=NativeCatchDayMenu.read(island)}
                    if utility == .nature{natureMenu=NativeNatureMenu.read(island)}
                }
            }
            lastCivilCheck=now
        }
        let elapsed=lastTime==0 || now<lastTime ? 0 : now-lastTime
        lastTime=now
        if !paused && !modal{
            let usePad=x==0 && z==0
            _=island.drive(elapsedNanoseconds:elapsed,dx:usePad ? padX : x,dz:usePad ? padZ : z,running:running)
        }
        let frame=island.frame
        let stamps=island.islandStamps() ?? 0
        if lastHud?.0 != frame.coins || lastHud?.1 != frame.pockets || lastHud?.2 != frame.capacity || lastHud?.3 != stamps || lastHud?.4 != unreadMail{
            lastHud=(frame.coins,frame.pockets,frame.capacity,stamps,unreadMail)
            hud="Coins "+String(frame.coins)+" • Stamps "+String(stamps)+" • Pockets "+String(frame.pockets)+"/"+String(frame.capacity)+" • Mail "+String(unreadMail)
        }
        if island.contextHint != lastHint{
            lastHint=island.contextHint
            if lastHint==19 {status="A fish is biting! Interact now."}
        }
        renderer?.requestVisual()
    }
    func camera(width:UInt32,height:UInt32)->DwMobileCameraV1?{island?.camera(view:view,width:width,height:height)}
}

@MainActor
final class IslandMetalRenderer:NSObject, MTKViewDelegate {
    weak var view:MTKView?
    private unowned let model:IslandModel
    private let device:MTLDevice
    private let queue:MTLCommandQueue
    private let pipeline:MTLRenderPipelineState
    private let depth:MTLDepthStencilState
    private var terrain:MTLBuffer?
    private var actor:MTLBuffer?
    private var drawing:CADisplayLink?
    private var previousCamera:DwMobileCameraV1?
    private var pendingCamera:DwMobileCameraV1?
    private var needsUpload=true
    init?(view:MTKView,model:IslandModel){
        guard let device=view.device,let queue=device.makeCommandQueue(),
              let library=device.makeDefaultLibrary(),
              let vs=library.makeFunction(name:"islandVertex"),let fs=library.makeFunction(name:"islandFragment") else{return nil}
        let pipeline=MTLRenderPipelineDescriptor();pipeline.vertexFunction=vs;pipeline.fragmentFunction=fs
        pipeline.colorAttachments[0].pixelFormat=view.colorPixelFormat;pipeline.depthAttachmentPixelFormat=view.depthStencilPixelFormat
        guard let p=try? device.makeRenderPipelineState(descriptor:pipeline) else{return nil}
        let depth=MTLDepthStencilDescriptor();depth.depthCompareFunction = .less; depth.isDepthWriteEnabled=true
        guard let d=device.makeDepthStencilState(descriptor:depth) else{return nil}
        self.view=view;self.model=model;self.device=device;self.queue=queue;self.pipeline=p;self.depth=d
        super.init()
        view.delegate=self;view.isPaused=true;view.enableSetNeedsDisplay=true
        model.renderer=self
        let link=CADisplayLink(target:self,selector:#selector(tick));link.add(to:.main,forMode:.common);drawing=link
    }
    func stop(){drawing?.invalidate();drawing=nil;model.save()}
    @objc private func tick(){model.advance(now:DispatchTime.now().uptimeNanoseconds)}
    private func upload(_ info:DwMobileGeometryV1,_ kind:UInt32)->MTLBuffer?{
        let n=Int(kind==1 ? info.terrain_bytes : info.actor_bytes)
        guard n>0,info.stride==24 else{return nil}
        var bytes=Data(count:n)
        guard model.island?.fillGeometry(token:info.token,kind:kind,output:&bytes)==true else{return nil}
        return bytes.withUnsafeBytes { raw in
            guard let p=raw.baseAddress else{return nil}
            return device.makeBuffer(bytes:p,length:n,options:.storageModeShared)
        }
    }
    func requestVisual(){
        guard let view,let island=model.island else{return}
        let update=island.refreshGeometry()
        guard let update else{return}
        if needsUpload || (update.changed & 1) != 0{terrain=upload(update.geometry,1)}
        if needsUpload || (update.changed & 2) != 0{actor=upload(update.geometry,2)}
        guard terrain != nil,actor != nil else{needsUpload=true;return}
        let uploadOccurred=needsUpload || update.changed != 0
        needsUpload=false
        guard var camera=model.camera(width:UInt32(max(1,Int(view.drawableSize.width))),height:UInt32(max(1,Int(view.drawableSize.height)))) else{return}
        let changed:Bool
        if var previous=previousCamera {
            changed=withUnsafeBytes(of:&camera){current in
                withUnsafeBytes(of:&previous){!current.elementsEqual($0)}
            }
        }else{changed=true}
        pendingCamera=camera
        if changed||uploadOccurred{view.setNeedsDisplay()}
    }
    func mtkView(_ view:MTKView,drawableSizeWillChange size:CGSize){previousCamera=nil;requestVisual()}
    func draw(in view:MTKView){
        guard var camera=pendingCamera,let terra=terrain,let avatar=actor,
              let drawable=view.currentDrawable,let pass=view.currentRenderPassDescriptor,
              let command=queue.makeCommandBuffer() else{return}
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].storeAction = .store
        pass.depthAttachment.loadAction = .clear
        pass.depthAttachment.storeAction = .dontCare
        pass.depthAttachment.clearDepth = 1.0
        pass.colorAttachments[0].clearColor=MTLClearColor(red:Double(camera.sky.0),green:Double(camera.sky.1),blue:Double(camera.sky.2),alpha:1)
        guard let draw=command.makeRenderCommandEncoder(descriptor:pass) else{return}
        draw.setRenderPipelineState(pipeline);draw.setDepthStencilState(depth)
        draw.setVertexBuffer(terra,offset:0,index:0)
        withUnsafeBytes(of:&camera.terrain){if let p=$0.baseAddress {draw.setVertexBytes(p,length:64,index:1)}}
        draw.drawPrimitives(type:.triangle,vertexStart:0,vertexCount:terra.length/24)
        draw.setVertexBuffer(avatar,offset:0,index:0)
        withUnsafeBytes(of:&camera.actor){if let p=$0.baseAddress {draw.setVertexBytes(p,length:64,index:1)}}
        draw.drawPrimitives(type:.triangle,vertexStart:0,vertexCount:avatar.length/24)
        draw.endEncoding();command.present(drawable);command.commit()
        previousCamera=camera
    }
}
