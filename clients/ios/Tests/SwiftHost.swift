import Foundation

@main
struct SwiftHost {
    static func main() {
        guard let a = IslandSession(seed: 42), let b = IslandSession(seed: 7) else {
            fatalError("Could not open two independent native sessions")
        }
        precondition(a.frame.valid == 1 && a.frame.x == 16500)
        precondition(a.step(dx: 100, dz: 0))
        precondition(a.frame.x == 16560 && a.frame.tick == 1)
        precondition(b.frame.tick == 0)
        precondition(a.tile(x: 16, z: 16) != nil && a.tile(x: -1, z: 0) == nil)
        var tiles = [UInt32](repeating: UInt32.max, count: 1025)
        precondition(a.fillTiles(&tiles) && tiles[1024] == UInt32.max)
        for i in 0..<1024 {
            precondition(a.tile(x:Int32(i%32),z:Int32(i/32)) == tiles[i])
        }
        var tooShort = [UInt32](repeating: 55,count: 1023)
        precondition(!a.fillTiles(&tooShort) && tooShort.allSatisfy { $0==55 })
        precondition(a.contextHint != nil && a.pickup()==0 && a.cycleTool(direction:1)==0)
        var friendshipWords=[UInt32](repeating:77,count:6);precondition(a.fillFriendshipReview(&friendshipWords)&&friendshipWords==[1,0,12,0,0,77])
        var ring=[UInt32](repeating:99,count:5);precondition(a.fillToolRing(&ring)&&ring==[1,0,1,0,99])
        precondition(a.chooseTool(expected:0,desired:4)==3&&a.chooseTool(expected:0,desired:0)==2&&a.chooseTool(expected:4,desired:0)==4)
        let ringMenu=NativeToolRingMenu.read(a)!
        precondition(ringMenu.options.count==6&&ringMenu.options[0].active&&ringMenu.options.filter{$0.owned}.count==1)
        let ownedRing=NativeToolRingMenu.decode([1,4,17,0])!
        precondition(ownedRing.options[4].active&&ownedRing.options[4].owned && !ownedRing.options[1].owned)
        precondition(NativeToolRingMenu.decode([1,4,1,0])==nil)
        precondition(NativeToolRingMenu.decode([1,0,1,1])==nil)
        let utc=TimeZone(secondsFromGMT:0)!
        var calendar=Calendar(identifier:.gregorian);calendar.timeZone=utc
        let instant=calendar.date(from:DateComponents(year:2027,month:1,day:1,hour:4,minute:59))!
        precondition(a.observeLocalClock(instant,timeZone:utc)?.gameplay_day==20261231)
        precondition(a.observeLocalClock(instant.addingTimeInterval(60),timeZone:utc)?.gameplay_day==20270101)
        precondition(a.setClock(year:2027,month:13,day:1,hour:5,minute:0)==nil)
        precondition(a.clock?.gameplay_day==20270101 && b.clock?.date==20000101)
        precondition(!a.netAiming && a.pressNet()==nil && a.releaseNet(token:1)==nil && !a.cancelNet())
        precondition(a.toolAction()?.kind==0)
        precondition(a.interact()?.kind==0)
        var pockets=[UInt32](repeating:0,count:30)
        precondition(a.fillPockets(&pockets))
        precondition(a.activatePocket(index:0,expected:pockets[0])==0)
        precondition(a.recipePreview(3)==4)
        precondition(a.craftRecipe(3)==4)
        precondition(a.improvementPreview(0)==2 && a.purchaseImprovement(0)==2)
        precondition(a.improvementCost(3)==300 && a.improvementCost(7)==80 && a.improvementCost(8)==120 && a.improvementCost(9)==160 && a.improvementCost(10)==100 && a.improvementCost(11)==240 && a.improvementCost(12)==3 && a.improvementCost(13)==nil)
        precondition(a.islandStamps()==0 && a.landscapeState()==256)
        precondition(a.toggleLandscape()==0 && a.selectLandscapeMaterial(1)==0)
        let fixture=try! String(contentsOfFile:"web/tests/fixtures/dw34-boardwalk.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        let previous=b.snapshot()!
        let snack=try! String(contentsOfFile:"web/tests/fixtures/mature-transplant-tree.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        var review=[UInt32](repeating:99,count:35)
        precondition(b.restore(Data(snack.utf8))&&b.fillSnackReview(&review)&&review[34]==99)
        precondition(Array(review[..<4])==[1,0,1,0])
        let snackMenu=NativeSnackPocketMenu.read(b)!
        precondition(snackMenu.title=="Pockets · Landscaping 0/3")
        let eatChoice=snackMenu.choices.first{$0.eat}!
        let plantChoice=snackMenu.choices.first{!$0.eat&&$0.label.hasPrefix("Plant sunpear")}!
        precondition(eatChoice.index==plantChoice.index&&eatChoice.expected==plantChoice.expected)
        var fullCharges=review;fullCharges[1]=3
        precondition(NativeSnackPocketMenu.decode(fullCharges)!.choices.allSatisfy{!$0.eat})
        var invalidFruit=review;invalidFruit[2]=99
        precondition(NativeSnackPocketMenu.decode(invalidFruit)==nil)
        precondition(NativeSnackPocketMenu.decode([0])==nil)
        let snackIndex=(4..<34).first{review[$0]&65535==8}!-4
        let snackWord=review[4+snackIndex]
        precondition(b.eatReviewed(index:-1,expected:snackWord,charges:0)==nil)
        precondition(b.eatReviewed(index:snackIndex,expected:snackWord,charges:1)==0)
        precondition(b.eatReviewed(index:snackIndex,expected:snackWord,charges:0)==1)
        precondition(b.fillSnackReview(&review)&&Array(review[..<4])==[1,1,0,0])
        precondition(b.eatReviewed(index:snackIndex,expected:snackWord,charges:0)==0&&b.restore(previous))
        precondition(b.restore(Data(fixture.utf8)))
        precondition(b.landscapeState()! & 1 == 1)
        precondition(b.toggleLandscape()==1 && b.selectLandscapeMaterial(3)==1)
        precondition(b.landscapeState()! & 0xffff == 771)
        precondition(b.toggleLandscape()==2)
        precondition(b.restore(previous))
        precondition(a.saleQuote(0)==0 && a.sellReviewed(0,0)==2)
        precondition(a.donationPreview(10)==2 && a.donate(10)==2)
        precondition(a.milestoneState()==0 && a.claimMilestone(0)==0)
        precondition(a.milestoneProgress(0)==5<<16)
        precondition(IslandMenus.choices(.trade,a)==nil)
        precondition(IslandMenus.choices(.landscape,a)==nil)
        let menuOriginal=b.snapshot()!
        let museum=try! String(contentsOfFile:"web/tests/fixtures/dw21-fossil-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(museum.utf8)))
        let beforeMenu=b.snapshot()!
        let counter=IslandMenus.choices(.trade,b)!
        let fossil=counter.first{$0.id==5}!
        precondition(fossil.quote==250 && fossil.ready)
        precondition(counter.first{$0.id==110}!.ready)
        precondition(b.snapshot()==beforeMenu)
        precondition(b.donate(10)==1 && b.sellReviewed(5,fossil.quote)==6)
        let afterDonation=IslandMenus.choices(.trade,b)!
        precondition(!afterDonation.first{$0.id==110}!.ready && afterDonation.first{$0.id==5}!.quote==0)
        let journal=try! String(contentsOfFile:"web/tests/fixtures/dw51-earned-milestones.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(journal.utf8)))
        precondition(IslandMenus.choices(.milestones,b)!.first{$0.id==5}!.ready)
        precondition(b.claimMilestone(5)==1)
        precondition(!IslandMenus.choices(.milestones,b)!.first{$0.id==5}!.ready)
        precondition(b.restore(menuOriginal))
        precondition(a.residentReview()?.resident==0)
        let previousNeighbor=b.snapshot()!
        let errand=try! String(contentsOfFile:"web/tests/fixtures/dw44-accepted-shell.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(errand.utf8)))
        let neighbor=b.residentReview()!
        precondition(neighbor.resident==2 && neighbor.errand==2)
        precondition(b.errandReviewed(day:neighbor.day,status:1,kind:neighbor.errand_kind)==2)
        precondition(b.giftReviewed(who:1,day:neighbor.day,item:1)==4)
        precondition(b.restore(previousNeighbor))
        for (name,kind,reward) in [("stone",UInt32(3),UInt32(90)),("wood",UInt32(4),UInt32(110))]{
            let fixture=try! String(contentsOfFile:"web/tests/fixtures/mira-"+name+"-request.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
            precondition(b.restore(Data(fixture.utf8)))
            let beforeCoins=b.frame.coins,request=IslandMenus.neighbor(b)!
            precondition(request.errand==1&&request.kind==kind&&request.reward==reward&&request.choices.last!.title.contains("Accept"))
            precondition(request.choices.last!.title.contains(name))
            let beforeRequest=b.snapshot()!
            precondition(b.errandReviewed(day:request.day-1,status:1,kind:kind)==2&&b.snapshot()==beforeRequest)
            precondition(b.errandReviewed(day:request.day,status:1,kind:kind)==1)
            let acceptedRequest=b.snapshot()!
            precondition(b.restore(acceptedRequest))
            let deliver=IslandMenus.neighbor(b)!
            precondition(deliver.errand==2&&deliver.choices.last!.title.contains("Deliver")&&deliver.choices.last!.title.contains(name))
            precondition(b.errandReviewed(day:deliver.day,status:1,kind:kind)==2&&b.snapshot()==acceptedRequest)
            precondition(b.errandReviewed(day:deliver.day,status:2,kind:kind)==1&&b.frame.coins==beforeCoins+UInt64(reward))
            let delivered=b.snapshot()!
            precondition(b.restore(delivered)&&IslandMenus.neighbor(b)?.errand==3)
            precondition(b.errandReviewed(day:deliver.day,status:2,kind:kind)==2&&b.snapshot()==delivered)
        }
        precondition(b.restore(previousNeighbor))
        precondition(IslandMenus.neighbor(a)==nil)
        let socialOriginal=b.snapshot()!
        let socialData=try! String(contentsOfFile:"web/tests/fixtures/dw44-accepted-shell.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(socialData.utf8)))
        let social=IslandMenus.neighbor(b)!
        precondition(social.line==b.dialogueText(resident:2,code:b.conversationCode()!)&&social.line.count>20)
        precondition(social.who==2 && social.errand==2 && social.name=="Mira Sedge" && social.choices.last!.title.contains("Deliver"))
        precondition(b.restore(socialOriginal))
        var chest=[UInt32](repeating:99,count:25)
        precondition(a.fillStorageReview(&chest) && chest[0]==0 && chest[24]==99)
        var shortChest=[UInt32](repeating:99,count:23)
        precondition(!a.fillStorageReview(&shortChest) && shortChest.allSatisfy{$0==99})
        let originalChest=b.snapshot()!
        let chestData=try! String(contentsOfFile:"web/tests/fixtures/dw38-stored-shell.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(chestData.utf8)) && b.fillStorageReview(&chest) && chest[0]==1)
        let expected=IslandSession.storageExpectation(chest,index:0)!
        let initial=b.snapshot()!
        precondition(b.storagePreview(kind:1,count:1,deposit:false)==1 && b.snapshot()==initial)
        precondition(b.storageTransferReviewed(kind:1,count:1,deposit:false,expected:expected)==1)
        precondition(b.storageTransferReviewed(kind:1,count:1,deposit:false,expected:expected)==7)
        precondition(b.fillStorageReview(&chest))
        precondition(b.storageTransferReviewed(kind:1,count:1,deposit:true,expected:IslandSession.storageExpectation(chest,index:0)!)==1)
        precondition(b.snapshot()==initial && b.restore(originalChest))
        let copperOriginal=b.snapshot()!
        let copperChest=try! String(contentsOfFile:"web/tests/fixtures/copperwake-chest.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        var expandedChest=[UInt32](repeating:99,count:27),shortExpanded=[UInt32](repeating:99,count:25)
        precondition(!a.fillStorageReviewV2(&shortExpanded)&&shortExpanded.allSatisfy{$0==99})
        precondition(b.restore(Data(copperChest.utf8))&&b.fillStorageReviewV2(&expandedChest)&&expandedChest[26]==99&&expandedChest[13]==1)
        let copperRow=IslandMenus.chest(b)!.rows.first{$0.id==20}!
        precondition(copperRow.name=="Copperwake"&&copperRow.held==1&&copperRow.stored==0)
        let copperExpected=IslandSession.storageExpectationV2(expandedChest,index:11)!
        precondition(copperRow.expected==copperExpected)
        precondition(b.storageTransferReviewed(kind:20,count:1,deposit:true,expected:copperExpected)==1)
        precondition(b.fillStorageReview(&chest)&&chest[1]==1&&chest[24]==99)
        precondition(b.fillStorageReviewV2(&expandedChest)&&expandedChest[13]==0&&expandedChest[25]==1)
        precondition(b.storageTransferReviewed(kind:20,count:1,deposit:false,expected:copperExpected)==7)
        precondition(b.storageTransferReviewed(kind:20,count:1,deposit:false,expected:IslandSession.storageExpectationV2(expandedChest,index:11)!)==1)
        let copperCounter=try! String(contentsOfFile:"web/tests/fixtures/copperwake-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(copperCounter.utf8))&&b.saleQuote(10)==520&&b.donationPreview(20)==1)
        var copperNature=[UInt32](repeating:99,count:21),shortCopperNature=[UInt32](repeating:99,count:19)
        precondition(!b.fillCollectionReview(&shortCopperNature)&&shortCopperNature.allSatisfy{$0==99})
        let copperNatureBefore=b.snapshot()!
        precondition(b.fillCollectionReview(&copperNature)&&copperNature[0]==1&&copperNature[7]==2&&copperNature[13]==2&&copperNature[20]==99)
        precondition(b.snapshot()==copperNatureBefore)
        let copperTrade=IslandMenus.choices(.trade,b)!
        precondition(copperTrade.first{$0.id==10}!.quote==520&&copperTrade.first{$0.id==120}!.ready)
        precondition(b.donate(20)==1&&b.sellReviewed(10,520)==6&&b.sellReviewed(10,260)==1)
        precondition(b.fillCollectionReview(&copperNature)&&copperNature[1]==32&&copperNature[7]==2&&copperNature[13]==0)
        let copperShore=try! String(contentsOfFile:"web/tests/fixtures/copperwake-shore.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(copperShore.utf8)))
        var copperSlots=[UInt32](repeating:0,count:30)
        precondition(b.fillPockets(&copperSlots))
        let copperSlot=copperSlots.firstIndex{$0&65535==20}!
        precondition(b.activatePocket(index:copperSlot,expected:copperSlots[copperSlot])==1)
        precondition(b.restore(copperOriginal))
        precondition(b.wildlifeText(index:5,part:0)=="Copperwake"&&b.wildlifeText(index:5,part:1)!.contains("June-August")&&b.wildlifeText(index:6,part:0)==nil)
        precondition(b.dialogueText(resident:2,code:1)!.contains("notebook")&&b.dialogueText(resident:2,code:19)==nil)
        precondition(Set((1...18).compactMap{b.dialogueText(resident:1,code:UInt32($0))}).count==18)
        let guideOriginal=b.snapshot()!
        var guideCalendar=Calendar(identifier:.gregorian);guideCalendar.timeZone=TimeZone(secondsFromGMT:0)!
        let summerEarly=guideCalendar.date(from:DateComponents(year:2027,month:7,day:1,hour:7,minute:59))!
        precondition(b.observeLocalClock(summerEarly,timeZone:guideCalendar.timeZone) != nil)
        let summer=NativeNatureMenu.read(b)!
        precondition(summer.rows[5].active&&summer.rows[5].window.contains("June-August") && !summer.rows[0].active)
        let summerLate=guideCalendar.date(from:DateComponents(year:2027,month:7,day:1,hour:8,minute:0))!
        precondition(b.observeLocalClock(summerLate,timeZone:guideCalendar.timeZone) != nil)
        precondition(!NativeNatureMenu.read(b)!.rows[5].active&&NativeNatureMenu.read(b)!.rows[0].active)
        let winterEve=guideCalendar.date(from:DateComponents(year:2027,month:11,day:30,hour:23,minute:59))!
        precondition(b.observeLocalClock(winterEve,timeZone:guideCalendar.timeZone) != nil)
        var forecast=[UInt32](repeating:123,count:7);var shortForecast=[UInt32](repeating:0,count:5)
        var eventWords=[UInt32](repeating:123,count:11),shortEvents=[UInt32](repeating:0,count:9)
        let eventBaseline=b.snapshot()!
        precondition(!b.fillIslandEvents(&shortEvents)&&b.fillIslandEvents(&eventWords))
        precondition(eventWords==[20271204,300,1320,0,1,20271219,480,1020,0,0,123])
        precondition(b.snapshot()==eventBaseline)
        precondition(!b.fillWeatherOutlook(&shortForecast)&&b.fillWeatherOutlook(&forecast))
        precondition(forecast[0]==20271201&&forecast[1]==0&&forecast[3]==20271201&&forecast[4]==180&&forecast[6]==123)
        let weather=NativeNatureMenu.read(b)!
        precondition(weather.events.count==2&&weather.events[0].label.contains("2027-12-04 05:00–22:00")&&weather.events[1].label.contains("Build Northlight pier first"))
        precondition(weather.outlook.count==2)
        precondition(weather.outlook[0].label.hasPrefix("2027-12-01 00:00"))
        precondition(weather.outlook[1].label.hasPrefix("2027-12-01 03:00"))
        precondition(b.restore(guideOriginal))
        let reviewOriginal=b.snapshot()!
        let reviewFixture=try! String(contentsOfFile:"web/tests/fixtures/dw21-fossil-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(reviewFixture.utf8)))
        var reviewFields=[UInt32](repeating:99,count:9),shortReview=[UInt32](repeating:99,count:7)
        precondition(!b.fillIslandReview(&shortReview)&&b.fillIslandReview(&reviewFields))
        precondition(reviewFields[0]==1&&reviewFields[8]==99&&b.islandReviewText(index:3,part:0)=="Nature exhibits")
        let reviewBaseline=b.snapshot()!
        precondition(b.fillIslandReview(&reviewFields)&&b.snapshot()==reviewBaseline)
        let flourishing=NativeFlourishingMenu.read(b)!
        precondition(flourishing.measures.count==5&&flourishing.measures[3].title=="Nature exhibits"&&flourishing.detail.contains("/ 100 points"))
        let oldNature=reviewFields[6]
        precondition(b.donate(10)==1&&b.fillIslandReview(&reviewFields)&&reviewFields[6]==oldNature+3)
        precondition(NativeFlourishingMenu.read(b)?.measures[3].score==oldNature+3)
        precondition(b.restore(reviewOriginal))
        let pierOriginal=b.snapshot()!
        let pierFixture=try! String(contentsOfFile:"web/tests/fixtures/side-table-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(pierFixture.utf8)));let pierCoins=b.frame.coins
        let pierMenu=IslandMenus.choices(.improvements,b)!.first{$0.id==11}!
        precondition(pierMenu.ready&&pierMenu.title=="Northlight pier"&&pierMenu.detail.contains("240"))
        precondition(b.prepareGeometry() != nil&&b.purchaseImprovement(11)==1&&b.frame.coins==pierCoins-240)
        precondition(b.refreshGeometry()?.changed==1&&b.purchaseImprovement(11)==3&&b.refreshGeometry()?.changed==0)
        let pierSave=b.snapshot()!;precondition(b.restore(pierSave)&&b.snapshot()==pierSave)
        precondition(b.restore(pierOriginal))
        let appearanceOriginal=b.snapshot()!
        let looksFixture=try! String(contentsOfFile:"web/tests/fixtures/side-table-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(looksFixture.utf8)))
        var looks=[UInt32](repeating:99,count:3),shortLooks=[UInt32](repeating:99,count:1)
        precondition(!b.fillAppearanceReview(&shortLooks)&&b.fillAppearanceReview(&looks))
        precondition(looks==[0,1,99]&&b.appearanceText(group:3,index:3)=="Short bun"&&b.appearancePalette(code:0,index:0)==0xe6b997)
        let appearanceMenu=NativeAppearanceMenu.read(b)!
        precondition(appearanceMenu.available&&appearanceMenu.groups.map{$0.count}==[5,5,3,4])
        precondition(appearanceMenu.groups[0][0].color==0xe6b997&&appearanceMenu.groups[3][3].name=="Short bun")
        precondition(appearanceMenu.desired([4,4,0,3])==804&&appearanceMenu.desired([5,0,0,0])==nil)
        precondition(b.prepareGeometry() != nil)
        precondition(b.changeAppearance(expected:1,desired:804)==4&&b.changeAppearance(expected:0,desired:804)==1)
        precondition(b.refreshGeometry()?.changed==2&&b.fillAppearanceReview(&looks)&&looks[0]==804)
        precondition(b.restore(appearanceOriginal))
        let largeChestOriginal=b.snapshot()!
        let readyChest=try! String(contentsOfFile:"web/tests/fixtures/dw72-chest-upgrade-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(readyChest.utf8))&&b.islandStamps()==3&&b.improvementPreview(12)==1)
        precondition(b.purchaseImprovement(12)==1&&b.purchaseImprovement(12)==3&&b.islandStamps()==0)
        let expandedDoc=try! String(contentsOfFile:"web/tests/fixtures/dw72-expanded-chest.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(expandedDoc.utf8)))
        let expandedMenu=IslandMenus.chest(b)!;precondition(expandedMenu.total==120&&expandedMenu.capacity==200&&expandedMenu.rows[0].stored==120&&expandedMenu.rows[0].depositMax==0&&expandedMenu.rows[0].withdrawMax==120)
        precondition(IslandMenus.improvementLabel(12)=="Home chest expansion"&&IslandMenus.improvementStatus(12,4)=="Need more island stamps"&&IslandMenus.improvementStatus(12,5)=="Expand your cottage first")
        var capacity=[UInt32](repeating:99,count:28),shortCapacity=[UInt32](repeating:99,count:26)
        precondition(!b.fillStorageReviewV3(&shortCapacity)&&b.fillStorageReviewV3(&capacity))
        var maxima=[UInt32](repeating:99,count:52),shortMaxima=[UInt32](repeating:99,count:50)
        precondition(!b.fillStorageReviewV4(&shortMaxima)&&b.fillStorageReviewV4(&maxima))
        precondition(maxima[26]==200&&maxima[27]==0&&maxima[39]==120&&maxima[51]==99)
        precondition(capacity[0]==1&&capacity[1]==120&&capacity[14]==120&&capacity[26]==200&&capacity[27]==99)
        precondition(b.storageTransferReviewed(kind:1,count:120,deposit:false,expected:IslandSession.storageExpectationV2(capacity,index:0)!)==1)
        precondition(b.fillStorageReviewV3(&capacity)&&capacity[2]==120&&capacity[1]==0)
        precondition(b.fillStorageReviewV4(&maxima)&&maxima[27]==120&&maxima[39]==0)
        precondition(IslandMenus.chest(b)!.rows[0].depositMax==120&&IslandMenus.chest(b)!.rows[0].withdrawMax==0)
        precondition(b.restore(largeChestOriginal))
        let catchOriginal=b.snapshot()!
        let catchFixture=try! String(contentsOfFile:"web/tests/fixtures/catch-day-ready.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(catchFixture.utf8)))
        let catchTime=guideCalendar.date(from:DateComponents(year:2027,month:1,day:17,hour:12,minute:0))!
        precondition(b.observeLocalClock(catchTime,timeZone:guideCalendar.timeZone) != nil)
        var catchDay=[UInt32](repeating:99,count:7),shortCatch=[UInt32](repeating:99,count:5)
        precondition(!b.fillCatchDayReview(&shortCatch)&&b.fillCatchDayReview(&catchDay))
        precondition(catchDay==[20270117,1,3,0,0,0,99])
        let catchMenu=NativeCatchDayMenu.read(b)!
        precondition(catchMenu.canClaim&&catchMenu.progress=="3 / 3 fish landed")
        precondition(b.claimCatchDay(day:20270116)==4&&b.claimCatchDay(day:20270117)==1&&b.frame.coins==460)
        precondition(b.claimCatchDay(day:20270117)==3&&b.fillCatchDayReview(&catchDay)&&catchDay[3]==1&&catchDay[4]==1&&catchDay[5]==1)
        let wonCatch=NativeCatchDayMenu.read(b)!
        precondition(!wonCatch.canClaim&&wonCatch.pennantLabels[0]=="Winter pennant: Collected")
        let newMilestones=IslandMenus.choices(.milestones,b)!
        precondition(newMilestones.count==15&&newMilestones[12].ready&&newMilestones[13].ready)
        precondition(b.claimMilestone(13)==1&&b.claimMilestone(12)==1&&b.claimMilestone(12)==2&&b.islandStamps()==2)
        let earnedMilestones=IslandMenus.choices(.milestones,b)!
        precondition(earnedMilestones[12].detail.contains("Claimed")&&earnedMilestones[13].detail.contains("Claimed"))
        let newStampSave=b.snapshot()!;precondition(b.restore(newStampSave)&&b.snapshot()==newStampSave)
        precondition(b.restore(catchOriginal))
        let trailOriginal=b.snapshot()!
        let trailFixture=try! String(contentsOfFile:"web/tests/fixtures/trail-final-station.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(trailFixture.utf8)))
        let trailTime=guideCalendar.date(from:DateComponents(year:2027,month:1,day:2,hour:12,minute:0))!
        precondition(b.observeLocalClock(trailTime,timeZone:guideCalendar.timeZone) != nil)
        var trail=[UInt32](repeating:99,count:6),shortTrail=[UInt32](repeating:99,count:4)
        precondition(!b.fillTrailReview(&shortTrail)&&b.fillTrailReview(&trail))
        precondition(trail==[20270102,4,7,0,0,99]&&b.trailText(station:4)=="West shell cove")
        let trailMenu=NativeTrailMenu.read(b)!
        precondition(trailMenu.canStamp&&trailMenu.shores.count==4&&trailMenu.shores.last!.standing)
        precondition(trailMenu.detail.contains("West shell cove"))
        precondition(b.stampTrail(day:trail[0],station:3)==4&&b.stampTrail(day:trailMenu.day,station:trailMenu.station)==2)
        let finishedTrail=NativeTrailMenu.read(b)!
        precondition(!finishedTrail.canStamp&&finishedTrail.keepsakeLabels[0]=="Winter: Collected"&&finishedTrail.completed==1)
        precondition(b.fillTrailReview(&trail)&&trail[2]==15&&trail[3]==1&&trail[4]==1)
        precondition(b.restore(trailOriginal))
        let postOriginal=b.snapshot()!
        let postDoc=try! String(contentsOfFile:"web/tests/fixtures/mail-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        var postFields=[UInt32](repeating:99,count:19),shortPost=[UInt32](repeating:99,count:17)
        precondition(!b.fillMailReview(&shortPost)&&shortPost.allSatisfy{$0==99})
        precondition(b.restore(Data(postDoc.utf8))&&b.fillMailReview(&postFields)&&postFields[18]==99&&postFields[2]==1&&postFields[4]==20270103)
        let postMenu=NativeMailMenu.read(b)!
        precondition(postMenu.available&&postMenu.unread==1&&postMenu.cards.count==1)
        let card=postMenu.cards[0]
        precondition(card.sender=="Alder Finch"&&card.date=="2027-01-03" && !card.read && card.text==b.mailText(card.kind))
        let postKind=postFields[5],postText=b.mailText(postFields[5])!
        precondition(postText.count>40&&b.mailText(0)==nil&&b.snapshot()==Data((try! String(contentsOfFile:"web/tests/fixtures/dw73-mail-counter.hex",encoding:.utf8)).trimmingCharacters(in:.whitespacesAndNewlines).utf8))
        precondition(b.readMail(day:20270103,kind:postKind)==1&&b.readMail(day:20270103,kind:postKind)==4)
        precondition(b.fillMailReview(&postFields)&&postFields[2]==0&&postFields[5]==postKind|128)
        let readMenu=NativeMailMenu.read(b)!
        precondition(readMenu.unread==0&&readMenu.cards[0].read&&readMenu.cards[0].text==postText)
        precondition(b.restore(postOriginal))
        let furnitureOriginal=b.snapshot()!
        let corner=try! String(contentsOfFile:"web/tests/fixtures/corner-seat.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        let legacyCorner=try! String(contentsOfFile:"web/tests/fixtures/legacy-corner-seat.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(corner.utf8)))
        precondition(!NativeTablePoseMenu.read(b)!.ready(18))
        precondition(b.restore(Data(legacyCorner.utf8)))
        let blockedSeat=NativeSeatPoseMenu.read(b)!
        precondition(!blockedSeat.ready(1)&&blockedSeat.label(1).contains("side table first"))
        let recoveryTable=NativeTablePoseMenu.read(b)!
        precondition(recoveryTable.ready(1)&&b.changeTable(expected:18,desired:1)==1)
        precondition(NativeSeatPoseMenu.read(b)!.ready(1)&&b.changeSeat(expected:66,desired:1)==1)
        precondition(b.restore(furnitureOriginal))
        precondition(IslandMenus.chest(a)==nil)
        let chestOriginal=b.snapshot()!
        let chestFixture=try! String(contentsOfFile:"web/tests/fixtures/dw38-stored-shell.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(chestFixture.utf8)))
        let chestMenu=IslandMenus.chest(b)!
        let shell=chestMenu.rows.first{$0.id==1}!
        precondition(shell.stored>0 && chestMenu.total>0)
        precondition(b.storageTransferReviewed(kind:1,count:1,deposit:false,expected:shell.expected)==1)
        precondition(b.storageTransferReviewed(kind:1,count:1,deposit:false,expected:shell.expected)==7)
        precondition(b.restore(chestOriginal))
        let proposedBackup=Data((try! String(contentsOfFile:"web/tests/fixtures/v0.22-sold-retained.hex",encoding:.utf8)).trimmingCharacters(in:.whitespacesAndNewlines).utf8)
        precondition(b.inspectBackup(proposedBackup)?.frame.coins==40)
        let retainedBackup=b.snapshot()!
        precondition(b.step(dx:100,dz:0))
        let changedBackup=b.snapshot()!
        precondition(b.restoreReviewed(proposedBackup,expected:retainedBackup)==3)
        precondition(b.snapshot()==changedBackup)
        precondition(b.restoreReviewed(proposedBackup,expected:changedBackup)==1)
        precondition(b.restore(retainedBackup))
        let url=URL(fileURLWithPath:"web/tests/fixtures/v0.22-sold-retained.hex")
        let portable=NativeBackup.read(url)!
        precondition(!portable.isEmpty && portable.count<=NativeBackup.limit)
        precondition(b.inspectBackup(portable)?.frame.coins==40)
        let ceiling=Data(repeating:65,count:8192)
        precondition(NativeBackup.normalize(ceiling)==Data(repeating:97,count:8192))
        precondition(NativeBackup.normalize(ceiling+Data([10]))?.count==8192)
        precondition(NativeBackup.normalize(ceiling+Data([13,10]))?.count==8192)
        precondition(NativeBackup.normalize(ceiling+Data([10,10]))==nil)
        precondition(NativeBackup.normalize(Data([0,0]))==nil)
        precondition(NativeBackup.description(day:20270101,coins:40,pockets:1,capacity:20).contains("40 coins"))
        let scratch=FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try! Data(repeating:97,count:8195).write(to:scratch)
        precondition(NativeBackup.read(scratch)==nil)
        try! FileManager.default.removeItem(at:scratch)
        if let directory=ProcessInfo.processInfo.environment["DRIFTWILLOW_INTERCHANGE"]{
            let folder=URL(fileURLWithPath:directory,isDirectory:true)
            let document=NativeBackup.read(folder.appendingPathComponent("desktop.driftwillow"))!
            let expected=Data((try! String(contentsOfFile:"web/tests/fixtures/dw73-developed-interchange.hex",encoding:.utf8)).trimmingCharacters(in:.whitespacesAndNewlines).utf8)
            precondition(document==expected)
            let original=b.snapshot()!
            let durable=folder.appendingPathComponent("ios-review-durable.hex")
            try! original.write(to:durable,options:.atomic)
            precondition(b.inspectBackup(document)?.gameplay_day==20270110)
            precondition(b.snapshot()==original && NativeBackup.read(durable)==original)
            precondition(b.step(dx:100,dz:0))
            let newer=b.snapshot()!
            precondition(b.restoreReviewed(document,expected:original)==3 && b.snapshot()==newer)
            precondition(NativeBackup.read(durable)==original)
            precondition(b.restoreReviewed(document,expected:newer)==1)
            let exported=b.snapshot()!
            precondition(exported==expected)
            try! exported.write(to:folder.appendingPathComponent("ios.driftwillow"),options:.atomic)
            precondition(b.restore(original))
        }
        precondition(a.styleReview()?.indoors==0)
        let styleOriginal=b.snapshot()!
        let wallpaper=try! String(contentsOfFile:"web/tests/fixtures/dw41-decor.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(wallpaper.utf8)))
        if b.styleReview()?.indoors==0{precondition(b.interact()?.code==1)}
        precondition(b.styleReview()?.decor==2)
        precondition(b.changeStyle(kind:1,expected:2)==1 && b.changeStyle(kind:1,expected:2)==4)
        precondition(b.styleReview()?.decor==3)
        let wardrobe=try! String(contentsOfFile:"web/tests/fixtures/dw53-wardrobe.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(wardrobe.utf8)))
        if b.styleReview()?.indoors==0{precondition(b.interact()?.code==1)}
        precondition(b.changeStyle(kind:2,expected:1)==1 && b.styleReview()?.outfit==2)
        precondition(b.restore(styleOriginal))
        precondition(IslandMenus.style(a)==nil)
        let homeOriginal=b.snapshot()!
        let homeWallpaper=try! String(contentsOfFile:"web/tests/fixtures/dw41-decor.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(homeWallpaper.utf8)))
        if IslandMenus.style(b)==nil{precondition(b.interact()?.code==1)}
        let palette=IslandMenus.style(b)!.first{$0.id==1}!
        precondition(palette.ready && palette.detail=="Sea glass")
        precondition(b.changeStyle(kind:palette.id,expected:palette.expected)==1)
        precondition(IslandMenus.style(b)!.first{$0.id==1}!.detail=="Evening ochre")
        precondition(b.restore(homeOriginal))
        var atlas=[UInt32](repeating:99,count:1031)
        precondition(a.fillAtlasReview(&atlas)&&atlas[1030]==99)
        var shortAtlas=[UInt32](repeating:99,count:1029)
        precondition(!a.fillAtlasReview(&shortAtlas)&&shortAtlas.allSatisfy{$0==99})
        let atlasOriginal=b.snapshot()!
        let pathData=try! String(contentsOfFile:"web/tests/fixtures/dw34-boardwalk.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(pathData.utf8))&&b.fillAtlasReview(&atlas))
        precondition(atlas[6..<1030].contains{($0>>7)&3==3})
        precondition(b.restore(atlasOriginal))
        let pureAtlasOriginal=b.snapshot()!
        let atlasPath=try! String(contentsOfFile:"web/tests/fixtures/dw34-boardwalk.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(atlasPath.utf8)))
        let nativeAtlas=NativeAtlasSnapshot.read(b)!
        let boardwalk=nativeAtlas.tiles.firstIndex{($0>>7)&3==3}!
        precondition(NativeAtlasSnapshot.describe(boardwalk,nativeAtlas.tiles[boardwalk]).contains("Boardwalk"))
        precondition(nativeAtlas.landmarks.contains{$0.name=="Your cottage"})
        precondition(NativeAtlasSnapshot.sector(0)=="A1" && NativeAtlasSnapshot.sector(1023)=="D4")
        precondition(NativeAtlasSnapshot.shifted(0,-1,-1)==0 && NativeAtlasSnapshot.shifted(1023,1,1)==1023)
        precondition(b.restore(pureAtlasOriginal))
        var nature=[UInt32](repeating:99,count:29)
        precondition(a.fillNatureReview(&nature)&&nature[28]==99&&nature[1]==0&&nature[2]==0)
        var shortNature=[UInt32](repeating:99,count:27)
        precondition(!a.fillNatureReview(&shortNature)&&shortNature.allSatisfy{$0==99})
        let natureBefore=b.snapshot()!
        let mothNature=try! String(contentsOfFile:"web/tests/fixtures/dw27-moth-donation.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(mothNature.utf8))&&b.fillNatureReview(&nature))
        precondition(nature[23]==13&&nature[24]>=1&&nature[27]==1&&nature[2]>=1)
        precondition(b.restore(natureBefore))
        let guideBefore=b.snapshot()!
        let oldMothGuide=try! String(contentsOfFile:"web/tests/fixtures/dw27-moth-donation.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(oldMothGuide.utf8)))
        let guide=NativeFieldGuide.read(b)!
        precondition(guide.exhibited>=1&&guide.entries.count==5)
        precondition(guide.entries.last!.name=="Amber lantern moth"&&guide.entries.last!.progress=="Exhibited")
        precondition(guide.entries.last!.habitat.contains("April through October"))
        precondition(NativeFieldGuide.read(a)!.entries.allSatisfy{$0.progress=="Not discovered"})
        precondition(b.restore(guideBefore))
        precondition(a.rugStyle()==0&&a.changeRug(expected:0,design:1)==0)
        let rugBefore=b.snapshot()!
        let rugFixture=try! String(contentsOfFile:"web/tests/fixtures/dw54-developed-interchange.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(rugFixture.utf8)))
        for _ in 0..<5{precondition(b.step(dx:-100,dz:0,running:true))}
        for _ in 0..<80{precondition(b.step(dx:0,dz:100,running:true))}
        precondition(b.interact()?.code==1)
        precondition(b.purchaseImprovement(7)==1 && b.purchaseImprovement(7)==3)
        precondition(b.interact()?.code==1 && b.rugStyle()==1)
        let rugOption=IslandMenus.style(b)!.first{$0.id==3}!
        precondition(rugOption.ready && rugOption.title=="Woven rug" && rugOption.detail=="Tidegrass")
        precondition(IslandMenus.improvementLabel(7)=="Woven rug" && IslandMenus.improvementStatus(7,4)=="Need more coins")
        precondition(IslandMenus.rugStatus(3).contains("Review again"))
        precondition(b.changeRug(expected:2,design:3)==3 && b.changeRug(expected:1,design:2)==1 && b.rugStyle()==2)
        precondition(IslandMenus.style(b)!.first{$0.id==3}!.detail=="Sunset")
        precondition(b.restore(b.snapshot()!)&&b.rugStyle()==2)
        var pose=[UInt32](repeating:99,count:8)
        precondition(b.fillRugPose(&pose)&&pose[7]==99&&pose[5]==0&&pose[6]==12)
        var shortPose=[UInt32](repeating:99,count:6)
        precondition(!b.fillRugPose(&shortPose))
        let poseBaseline=b.snapshot()!
        let rugMenu=NativeRugPoseMenu.read(b)!
        precondition(rugMenu.grid(0).filter{$0=="R"}.count==12 && rugMenu.grid(1).filter{$0=="R"}.isEmpty)
        precondition(rugMenu.detail(1)=="Rug stowed"&&rugMenu.moved(0,1,1,rotate:true)==85)
        let candidate=b.adjustRugPose(candidate:0,dx:1,dz:1,rotate:true)!
        precondition(candidate==85&&b.previewRugPose(expected:0,desired:candidate)==1&&b.snapshot()==poseBaseline)
        precondition(b.changeRugPose(expected:0,desired:candidate)==1 && b.changeRugPose(expected:0,desired:1)==3 && b.fillRugPose(&pose)&&pose[6]==85)
        precondition(b.changeRugPose(expected:candidate,desired:1)==1&&b.fillRugPose(&pose)&&pose[6]==0)
        precondition(b.restore(rugBefore))
        let tableBefore=b.snapshot()!
        let tableFixture=try! String(contentsOfFile:"web/tests/fixtures/side-table-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(tableFixture.utf8))&&b.purchaseImprovement(8)==1&&b.purchaseImprovement(8)==3)
        precondition(b.interact()?.code==1)
        var table=[UInt32](repeating:99,count:8)
        precondition(b.fillTableReview(&table)&&table[7]==99&&table[4]==1&&table[5]&(1<<19) != 0)
        let tableMenu=NativeTablePoseMenu.read(b)!
        precondition(tableMenu.ready(21) && !tableMenu.ready(2) && tableMenu.label(21)=="Column 4, row 3")
        let tableBaseline=b.snapshot()!
        precondition(b.previewTable(expected:1,desired:21)==1&&b.snapshot()==tableBaseline)
        precondition(b.changeTable(expected:1,desired:21)==1&&b.changeTable(expected:1,desired:1)==3&&b.fillTableReview(&table)&&table[4]==21)
        precondition(b.changeTable(expected:21,desired:1)==1)
        precondition(b.restore(Data(tableFixture.utf8))&&b.purchaseImprovement(9)==1&&b.purchaseImprovement(9)==3)
        precondition(b.interact()?.code==1)
        var seat=[UInt32](repeating:99,count:10)
        precondition(b.fillSeatReview(&seat)&&seat[9]==99&&seat[4]==1)
        precondition(IslandMenus.improvementLabel(9)=="Window seat")
        let seatMenu=NativeSeatPoseMenu.read(b)!
        precondition(seatMenu.ready(20)&&seatMenu.ready(84) && !seatMenu.ready(2) && !seatMenu.ready(130)&&seatMenu.label(84)=="Column 3, row 3 · vertical")
        let seatBefore=b.snapshot()!
        precondition(b.previewSeat(expected:1,desired:20)==1&&b.snapshot()==seatBefore)
        precondition(b.changeSeat(expected:1,desired:20)==1&&b.changeSeat(expected:1,desired:1)==3&&b.changeSeat(expected:20,desired:84)==1&&b.fillSeatReview(&seat)&&seat[4]==84)
        precondition(b.changeSeat(expected:84,desired:1)==1&&b.restore(tableBefore))
        let marketBefore=b.snapshot()!;precondition(b.restore(Data(tableFixture.utf8)))
        precondition(b.setClock(year:2027,month:1,day:3,hour:5,minute:0) != nil)
        var market=[UInt64](repeating:99,count:10)
        precondition(b.fillMarketReview(&market)&&market[9]==99&&market[1]==1&&market[3]==1)
        let oldMarket=market
        precondition(b.marketTrade(slot:UInt32(market[2]),price:UInt32(market[4]),held:0,balance:market[7],count:2)==1)
        precondition(b.marketTrade(slot:UInt32(oldMarket[2]),price:UInt32(oldMarket[4]),held:0,balance:oldMarket[7],count:2)==3)
        precondition(b.fillMarketReview(&market)&&market[5]==2&&market[7]==oldMarket[7]-2*oldMarket[4])
        let reviewedMarket=NativeMarketMenu.read(b)!
        precondition(reviewedMarket.open&&reviewedMarket.held==2&&reviewedMarket.detail.contains("Buy")&&reviewedMarket.total(1).contains("Total cost")&&reviewedMarket.summary.contains("2 held"))
        precondition(b.restore(marketBefore))
        let cultivarBefore=b.snapshot()!;let cultivarFixture=try! String(contentsOfFile:"web/tests/fixtures/cultivar-parent.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(cultivarFixture.utf8))&&b.setClock(year:2027,month:1,day:1,hour:12,minute:0) != nil)
        var cultivar=[UInt32](repeating:99,count:6)
        precondition(b.fillCultivarReview(&cultivar)&&cultivar==[1,1,3,17,17,99])
        let seeds=NativeCultivarMenu.read(b)!;precondition(seeds.ready(0)&&seeds.ready(1) && !seeds.ready(2) && !seeds.ready(4))
        let seedBaseline=b.snapshot()!;precondition(b.plantCultivar(x:16,z:17,design:1)==5&&b.snapshot()==seedBaseline)
        precondition(b.plantCultivar(x:17,z:17,design:1)==1&&b.fillCultivarReview(&cultivar)&&cultivar[1]==0)
        precondition(b.restore(cultivarBefore))
        let roofBefore=b.snapshot()!
        let roofFixture=try! String(contentsOfFile:"web/tests/fixtures/side-table-counter.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(roofFixture.utf8)))
        var roof=[UInt32](repeating:99,count:4)
        precondition(b.fillRoofReview(&roof)&&roof==[1,0,0,99])
        precondition(NativeRoofMenu.read(b)==nil)
        precondition(b.purchaseImprovement(1)==1&&b.fillRoofReview(&roof)&&roof[1]==1)
        let roofMenu=NativeRoofMenu.read(b)!;precondition(!roofMenu.canApply(0)&&roofMenu.canApply(2) && !roofMenu.canApply(4))
        precondition(b.changeRoofFinish(expected:1,design:2)==3)
        precondition(b.changeRoofFinish(expected:0,design:2)==1&&b.fillRoofReview(&roof)&&roof[2]==2)
        precondition(b.restore(roofBefore))
        let fenceBefore=b.snapshot()!
        let fenceFixture=try! String(contentsOfFile:"web/tests/fixtures/fence-site.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(fenceFixture.utf8)));var fence=[UInt32](repeating:99,count:8)
        precondition(b.fillFenceReview(&fence));let target=fence[1]
        precondition(fence==[1,target,0,8,0,1,1,99])
        let fenceMenu=NativeFenceMenu.read(b)!;precondition(fenceMenu.canApply(1)&&fenceMenu.canApply(2) && !fenceMenu.canApply(0) && !fenceMenu.canApply(3))
        precondition(IslandMenus.improvementLabel(10)=="Cedar fence kit")
        precondition(b.changeFence(target:target+1,expected:0,desired:1)==5)
        precondition(b.changeFence(target:target,expected:0,desired:1)==1&&b.fillFenceReview(&fence))
        precondition(fence==[1,target,1,7,2,0,1,99])
        precondition(b.changeFence(target:target,expected:1,desired:0)==2&&b.restore(fenceBefore))
        let careBefore=b.snapshot()!
        let careFixture=try! String(contentsOfFile:"web/tests/fixtures/care-last-shell.hex",encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
        precondition(b.restore(Data(careFixture.utf8)));var care=[UInt32](repeating:99,count:9)
        precondition(b.fillCareReview(&care)&&care==[1,20270101,1,1,1,1,0,0,99])
        let incomplete=NativeCareMenu.read(b)!;precondition(!incomplete.ready)
        precondition(b.claimCareReward(day:20270101)==2&&b.pickup()==1)
        let complete=NativeCareMenu.read(b)!;precondition(complete.ready)
        precondition(b.claimCareReward(day:20270101)==1&&b.fillCareReview(&care)&&care==[1,20270101,1,2,1,1,1,1,99])
        precondition(b.claimCareReward(day:20270101)==3&&b.restore(careBefore))
        precondition(a.camera(view:0,width:720,height:1280)?.valid==1)
        precondition(a.camera(view:3,width:720,height:1280)==nil)
        guard let g=a.prepareGeometry() else { fatalError("geometry") }
        precondition(g.stride==24)
        var vertices=Data(count:Int(g.terrain_bytes))
        precondition(a.fillGeometry(token:g.token,kind:1,output:&vertices))
        var short=Data(repeating:7,count:Int(g.actor_bytes)-1)
        precondition(!a.fillGeometry(token:g.token,kind:2,output:&short))
        precondition(short.allSatisfy{$0==7})
        guard let second=a.prepareGeometry() else { fatalError("second geometry") }
        precondition(second.token != g.token)
        precondition(!a.fillGeometry(token:g.token,kind:1,output:&vertices))
        precondition(a.drive(elapsedNanoseconds:8_000_000,dx:0,dz:0)==0)
        precondition(a.resetDriver())
        precondition(a.drive(elapsedNanoseconds:8_000_000,dx:0,dz:0)==0)
        precondition(a.resetDriver())
        guard let same=a.refreshGeometry() else {fatalError("geometry refresh")}
        precondition(same.geometry.token==second.token && same.changed==0)
        precondition(a.setControlProfile(0))
        precondition(a.controls(mask:2)?.action_valid==0)
        precondition(a.controls(mask:0)?.valid==1)
        precondition(a.controls(mask:2)?.action_valid==1)
        precondition(a.resetDriver())
        precondition(IslandSession.axis(0.5)==50)
        guard let snapshot = a.snapshot() else { fatalError("Missing snapshot") }
        precondition(b.restore(snapshot))
        precondition(a.frame.x == b.frame.x && a.frame.tick == b.frame.tick)
        precondition(b.snapshot() == snapshot)
        precondition(!b.restore(Data([0xff])))
        precondition(b.snapshot() == snapshot)
        precondition(a.close() && !a.close() && a.frame.valid == 0)
        precondition(a.snapshot() == nil && a.contextHint == nil && a.pickup() == nil)
        precondition(b.close())
        print("Swift native host verified \(snapshot.count) portable bytes, independent Rust handles, and exact restore")
    }
}
