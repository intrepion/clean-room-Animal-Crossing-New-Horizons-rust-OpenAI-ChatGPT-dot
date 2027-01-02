import Foundation

enum IslandUtility:String,Identifiable {
    case workbench="Workbench", improvements="Improvements", landscape="Landscape", trade="Cottage counter", milestones="Island journal", neighbor="Neighbor", chest="Home chest", style="Cottage style", market="Saltroot market", seeds="Dawnbell seeds", roof="Cottage roof", care="Daily island care", fence="Cedar fence", nature="Nature journal", mail="Island mail", trail="Tideglass Trail", catchDay="Northlight Catch Day", appearance="Explorer appearance", flourishing="Island flourishing", atlas="Island atlas"
    var id:String{rawValue}
}
struct NativeMenuChoice:Identifiable {
    let id:UInt32
    let title:String
    let detail:String
    let ready:Bool
    var quote:UInt32=0
    var expected:UInt32=0
}
struct NativeNeighborMenu {
    let who:UInt32
    let day:UInt32
    let name:String
    let line:String
    let friendship:UInt32
    let errand:UInt32
    let kind:UInt32
    let reward:UInt32
    let choices:[NativeMenuChoice]
}
struct NativeChestRow:Identifiable{
    let id:UInt32
    let name:String
    let held:UInt32
    let stored:UInt32
    let expected:UInt64
    let depositMax:UInt32
    let withdrawMax:UInt32
}
struct NativeChestMenu{
    let total:UInt32
    let capacity:UInt32
    let rows:[NativeChestRow]
}
/// Presentation-only quotes and journal rows built from the same live native session.
enum IslandMenus {
    static func improvementLabel(_ id:UInt32)->String{
        ["Cedar bench","Cottage expansion","Decor palettes","Landscape permit","Wardrobe","Pocket expansion","Invite Mira","Woven rug","Cedar side table","Window seat","Cedar fence kit","Northlight pier","Home chest expansion"][Int(id)]
    }
    static func improvementStatus(_ id:UInt32,_ code:UInt32)->String{
        switch code{
        case 1:return "Ready"
        case 2:return "Face the cottage counter"
        case 3:return "Already owned"
        case 4:return id==6 ? "No suitable site" : ((4...5).contains(id)||id==12) ? "Need more island stamps" : "Need more coins"
        case 5:return (id==6||id==12) ? "Expand your cottage first" : "Pockets full"
        default:return "Unavailable"
        }
    }
    static var saleNames:[String]{
        ["Shells","Silverfin","Moonstripe","Dawnbells","Sunpears","Fossils","Cedarwings","Amber lantern moths","Stones","Wood","Copperwake"]
    }
    static var milestoneNames:[String]{
        ["Shore Walker","Patient Angler","Garden Keeper","Orchard Planter","Collection Maker","Room to Grow","Good Neighbor","Stone Gatherer","Timber Tender","Helping Hand","Daily Care","Tideglass Seasons","Northlight Catch","Pier Builder","Fish Variety"]
    }
    static func donationStatus(_ code:UInt32)->String {
        switch code{case 1:return "Ready to donate";case 2:return "Face the cottage counter";case 3:return "No retained specimen";case 4:return "Already exhibited";case 5:return "Island ledger unavailable";default:return "Donation unavailable"}
    }
    static func saleStatus(_ code:UInt32)->String {
        switch code{case 2:return "Face the cottage counter.";case 3:return "No retained finds of this kind.";case 4:return "Island ledger unavailable.";case 6:return "Your quote changed. Review again.";default:return "Sale unavailable."}
    }
    static func giftStatus(_ code:UInt32)->String{
        switch code{case 1:return "Ready to offer";case 2:return "Already gifted today";case 3:return "No retained item";case 4:return "Greet your neighbor first";case 5:return "Friendship is full";default:return "Unavailable"}
    }
    static func neighbor(_ island:IslandSession)->NativeNeighborMenu?{
        guard let r=island.residentReview(),r.resident==1 || r.resident==2 else{return nil}
        let name=r.resident==2 ? "Mira Sedge" : "Alder Finch"
        guard let code=island.conversationCode(),let line=island.dialogueText(resident:r.resident,code:code) else{return nil}
        let gifts:[(UInt32,String,UInt32)]=[(1,"Shell",r.shell),(6,"Dawnbell",r.flower),(8,"Sunpear",r.fruit)]
        var choices=gifts.map{id,name,code in NativeMenuChoice(id:id,title:"Offer "+name,detail:giftStatus(code),ready:code==1)}
        if r.resident==2{
            let item=[1:"shell",2:"twig",3:"stone",4:"wood"][r.errand_kind] ?? "item"
            let title=r.errand==1 ? "Accept a "+item+" errand" : r.errand==2 ? "Deliver one "+item : r.errand==3 ? "Today's errand is complete" : "No errand offered"
            let detail=r.errand==1 || r.errand==2 ? String(r.reward)+" coins on delivery" : ""
            choices.append(NativeMenuChoice(id:100,title:title,detail:detail,ready:r.errand==1 || r.errand==2))
        }
        return NativeNeighborMenu(who:r.resident,day:r.day,name:name,line:line,friendship:r.friendship,errand:r.errand,kind:r.errand_kind,reward:r.reward,choices:choices)
    }
    static func storageStatus(_ code:UInt32)->String{
        switch code{case 1:return "Transfer complete.";case 2:return "Face the home chest.";case 3:return "Invalid transfer.";case 4:return "Not enough items.";case 5:return "The chest is full.";case 6:return "Your pockets are full.";case 7:return "Storage contents changed. Review again.";default:return "Storage unavailable."}
    }
    static func chest(_ island:IslandSession)->NativeChestMenu?{
        var fields=Array(repeating:UInt32(0),count:51)
        guard island.fillStorageReviewV4(&fields),fields[0]==1,[100,200].contains(fields[26]),fields[1]<=fields[26] else{return nil}
        let names=["Shell","Twig","Dawnbell","Sunpear","Silverfin","Moonstripe","Fossil","Cedarwing","Amber lantern moth","Stone","Wood","Copperwake"]
        var rows:[NativeChestRow]=[]
        for (index,kind) in IslandSession.storageKindsV2.enumerated(){
            let held=fields[2+index],stored=fields[14+index],deposit=fields[27+index],withdraw=fields[39+index]
            guard deposit<=min(held,fields[26]-fields[1]),withdraw<=stored,let expected=IslandSession.storageExpectationV2(fields,index:index) else{return nil}
            rows.append(NativeChestRow(id:kind,name:names[index],held:held,stored:stored,expected:expected,depositMax:deposit,withdrawMax:withdraw))
        }
        return NativeChestMenu(total:fields[1],capacity:fields[26],rows:rows)
    }
    static func styleName(_ kind:UInt32,_ value:UInt32)->String{
        let names:[String]
        switch kind{
        case 0:names=["By the walls","Framed window"]
        case 1:names=["Locked","Original","Sea glass","Evening ochre"]
        case 2:names=["Locked","Original","Kelp green","Berry","Twilight"]
        case 3:names=["Locked","Tidegrass","Sunset","Storm"]
        default:return "Unavailable"
        }
        return names.indices.contains(Int(value)) ? names[Int(value)] : "Unavailable"
    }
    static func rugStatus(_ code:UInt32)->String{
        switch code{case 0:return "Enter the cottage with an owned rug.";case 2:return "Invalid rug pattern.";case 3:return "Rug changed. Review again.";default:return "Rug unavailable."}
    }
    static func styleStatus(_ code:UInt32)->String{
        switch code{case 0:return "Not available in the cottage.";case 2:return "Invalid style.";case 3:return "Step clear of the new furniture first.";case 4:return "Style changed. Review again.";default:return "Style unavailable."}
    }
    static func style(_ island:IslandSession)->[NativeMenuChoice]?{
        guard let r=island.styleReview(),r.indoors==1 else{return nil}
        let rug=island.rugStyle() ?? 0
        return [
            NativeMenuChoice(id:0,title:"Furniture",detail:styleName(0,r.layout)+(r.next_layout_status==1 ? "" : " • Step clear first"),ready:r.next_layout_status==1,expected:r.layout),
            NativeMenuChoice(id:1,title:"Wallpaper",detail:styleName(1,r.decor),ready:r.decor != 0,expected:r.decor),
            NativeMenuChoice(id:2,title:"Outfit",detail:styleName(2,r.outfit),ready:r.outfit != 0,expected:r.outfit),
            NativeMenuChoice(id:3,title:"Woven rug",detail:styleName(3,rug),ready:rug != 0,expected:rug),
        ]
    }
    static func choices(_ selected:IslandUtility,_ island:IslandSession)->[NativeMenuChoice]?{
        var rows:[NativeMenuChoice]=[]
        switch selected{
        case .neighbor:return neighbor(island)?.choices
        case .chest,.market,.seeds,.roof,.care,.fence,.nature,.mail,.trail,.appearance,.flourishing,.catchDay:return nil
        case .style:return style(island)
        case .atlas:return nil
        case .workbench:
            let recipes:[(UInt32,String)]=[(3,"Fishing rod"),(7,"Watering can"),(9,"Shovel"),(11,"Net"),(17,"Axe"),(19,"Coastal lantern")]
            rows=recipes.map{id,name in
                let code=island.recipePreview(id) ?? 0
                let detail=["Unavailable","Ready to craft","Already owned","Missing ingredients","Face the cottage workbench","Pockets full"]
                return NativeMenuChoice(id:id,title:name,detail:Int(code)<detail.count ? detail[Int(code)] : "Unavailable",ready:code==1)
            }
        case .improvements:
            rows=(0...12).map{index in
                let id=UInt32(index),cost=island.improvementCost(UInt32(index)) ?? 0
                let code=island.improvementPreview(id) ?? 0
                let price=id==6 ? "Free" : String(cost)+((id<4 || (id>=7&&id<12)) ? " coins" : " island stamps")
                return NativeMenuChoice(id:id,title:improvementLabel(id),detail:price+" • "+improvementStatus(id,code),ready:code==1)
            }
        case .trade:
            guard let counter=island.donationPreview(4),counter != 2 else{return nil}
            rows=saleNames.enumerated().map{index,name in
                let id=UInt32(index),quote=island.saleQuote(UInt32(index)) ?? 0
                return NativeMenuChoice(id:id,title:"Sell "+name,detail:quote>0 ? String(quote)+" coins for all retained" : "None retained",ready:quote>0,quote:quote)
            }
            let specimens:[(UInt32,String)]=[(4,"Silverfin"),(5,"Moonstripe"),(10,"Fossil"),(12,"Cedarwing"),(13,"Amber lantern moth"),(20,"Copperwake")]
            for (id,name) in specimens{
                let code=island.donationPreview(id) ?? 0
                rows.append(NativeMenuChoice(id:100+id,title:"Donate "+name,detail:donationStatus(code)+" • No coin reward",ready:code==1))
            }
        case .milestones:
            guard let state=island.milestoneState() else{return nil}
            rows=milestoneNames.enumerated().map{index,name in
                let id=UInt32(index),progress=island.milestoneProgress(UInt32(index)) ?? 0
                let claimed=(state&(1<<(16+id))) != 0,earned=(state&(1<<id)) != 0
                let stateLabel=claimed ? "Claimed" : earned ? "Claim stamp" : "In progress"
                let detail=String(progress&65535)+"/"+String(progress>>16)+" • "+stateLabel
                return NativeMenuChoice(id:id,title:name,detail:detail,ready:earned && !claimed)
            }
        case .landscape:
            guard let state=island.landscapeState(),state&1 != 0 else {return nil}
            let active=state&2 != 0, material=(state>>8)&255
            rows=[NativeMenuChoice(id:0,title:active ? "Finish landscaping" : "Begin landscaping",detail:"Interact to lay or erase paths",ready:true)]
            if active{
                for (index,label) in ["Packed earth","Flagstone","Boardwalk"].enumerated(){
                    let id=UInt32(index+1)
                    rows.append(NativeMenuChoice(id:id,title:label,detail:id==material ? "Selected" : "",ready:true))
                }
            }
        }
        return rows
    }
}


/// Portable document reads are bounded independently of the storage provider.
enum NativeBackup {
    static let limit=8192
    static let documentLimit=limit+2
    /// Canonical ASCII hex payload; one terminal LF or CRLF is accepted.
    static func normalize(_ input:Data)->Data?{
        guard !input.isEmpty,input.count<=documentLimit else{return nil}
        var data=input
        if data.last==10{data.removeLast();if data.last==13{data.removeLast()}}
        guard (2...limit).contains(data.count),data.count%2==0 else{return nil}
        for i in data.indices{
            let value=data[i]
            switch value{
            case 48...57,97...102:break
            case 65...70:data[i]=value+32
            default:return nil
            }
        }
        return data
    }
    static func read(_ url:URL)->Data?{
        guard let file=try? FileHandle(forReadingFrom:url) else{return nil}
        defer{try? file.close()}
        var data=Data()
        data.reserveCapacity(documentLimit+1)
        do{
            while data.count<=documentLimit {
                guard let next=try file.read(upToCount:documentLimit+1-data.count),!next.isEmpty else{break}
                data.append(next)
            }
        }catch{return nil}
        return normalize(data)
    }
    static func description(day:UInt32,coins:UInt64,pockets:UInt32,capacity:UInt32)->String{
        "Island day "+String(day)+" • "+String(coins)+" coins • "+String(pockets)+"/"+String(capacity)+" pockets"
    }
}
struct NativeImportReview{
    let token:UInt64
    let proposal:Data
    let baseline:Data
    let description:String
}

/// Read-only original atlas projection, with no dependency on a UI framework.
struct NativeAtlasPlace:Identifiable{
    let id:Int
    let name:String
    let detail:String
    let tile:Int?
}
struct NativeAtlasSnapshot{
    let x:UInt32
    let z:UInt32
    let indoors:Bool
    let day:UInt32
    let bench:UInt32
    let lantern:UInt32
    let tiles:[UInt32]
    var paths:Int{tiles.filter{($0>>7)&3 != 0}.count}
    var trees:Int{tiles.filter{($0>>9)&7 != 0}.count}
    var playerTile:Int{min(31,Int(z/1000))*32+min(31,Int(x/1000))}
    static func read(_ island:IslandSession)->Self?{
        var words=[UInt32](repeating:0,count:1030)
        guard island.fillAtlasReview(&words),words[0]<32000,words[1]<32000 else{return nil}
        return Self(x:words[0],z:words[1],indoors:words[2] != 0,day:words[3],bench:words[4],lantern:words[5],tiles:Array(words[6..<1030]))
    }
    static func sector(_ index:Int)->String{
        let i=min(1023,max(0,index))
        return ["A","B","C","D"][(i%32)/8]+String(i/256+1)
    }
    static func shifted(_ index:Int,_ dx:Int,_ dz:Int)->Int{
        let i=min(1023,max(0,index))
        return min(31,max(0,i/32+dz))*32+min(31,max(0,i%32+dx))
    }
    static func describe(_ index:Int,_ word:UInt32)->String{
        let path=(word>>7)&3, orchard=(word>>9)&7, resident=(word>>12)&3, feature=(word>>3)&15
        let label:String
        if path != 0 {label=["","Packed-earth path","Flagstone path","Boardwalk"][Int(path)]}
        else if orchard != 0 {label=orchard==4 ? "Planted sunpear tree":"Young sunpear tree"}
        else if feature==6 {label=resident==2 ? "Mira Sedge":"Alder Finch"}
        else if feature==9 {label="Cedar bench facing "+["north","east","south","west"][Int((word>>14)&3)]}
        else if feature==10 {label="Coastal lantern • "+(((word>>16)&1)==1 ? "lit":"unlit")}
        else if feature != 0 {
            let labels=["","Coastal tree","Weathered stone","Shell","Your cottage","Fallen twig","Neighbor","Dawnbell garden","Young sunpear tree"]
            label=labels.indices.contains(Int(feature)) ? labels[Int(feature)]:"Island feature"
        } else {
            let terrain=word&7
            label=terrain<4 ? ["Open sea","Sandy shore","Grass","Northlight pier"][Int(terrain)]:"Unknown terrain"
        }
        return sector(index)+" • "+label
    }
    static func rgb(_ word:UInt32)->UInt32{
        let path=(word>>7)&3, orchard=(word>>9)&7, feature=(word>>3)&15
        if path != 0{return [0,0xbf996d,0x9aada7,0xb98b61][Int(path)]}
        switch feature {
        case 4:return 0x845442
        case 7:return 0x96704e
        case 10:return 0xe4b05e
        case 9:return 0xb98b61
        case 6:return (word>>12)&3==2 ? 0x9879a3:0x597f83
        case 2:return 0xa7aaa2
        case 3:return 0xfff1c7
        default:break
        }
        if orchard==4 || feature==1{return 0x355d4a}
        if orchard>0{return 0xa8cb83}
        switch word&7{case 1:return 0xefd39a;case 2:return 0x7fad6c;case 3:return 0xa8734a;default:return 0x9bcace}
    }
    var landmarks:[NativeAtlasPlace]{
        var result=[NativeAtlasPlace]()
        for (index,word) in tiles.enumerated(){
            let name:String
            switch (word>>3)&15{
            case 4:name="Your cottage"
            case 6:name=(word>>12)&3==2 ? "Mira Sedge":"Alder Finch"
            case 9:name="Cedar bench"
            case 10:name="Coastal lantern"
            default:continue
            }
            result.append(NativeAtlasPlace(id:index,name:name,detail:Self.describe(index,word),tile:index))
        }
        if bench==1{result.append(NativeAtlasPlace(id:1024,name:"Cedar bench",detail:"In pockets",tile:nil))}
        if lantern==1{result.append(NativeAtlasPlace(id:1025,name:"Coastal lantern",detail:"In pockets",tile:nil))}
        return result.sorted{$0.name<$1.name}
    }
}

struct NativeFieldGuideEntry:Identifiable{
    let id:UInt32
    let lifetime:UInt32
    let held:UInt32
    let stored:UInt32
    let donated:Bool
    var name:String{
        switch id{case 4:return "Silverfin";case 5:return "Moonstripe";case 10:return "Coastal fossil";case 12:return "Cedarwing";case 13:return "Amber lantern moth";default:return "Unknown specimen"}
    }
    var habitat:String{
        switch id{
        case 4:return "Fish from sandy shores during dawn and day."
        case 5:return "Fish from sandy shores at dusk and night."
        case 10:return "Dig marked ground with a shovel."
        case 12:return "Coastal trees, year-round. Approach without running."
        case 13:return "Coastal trees from April through October. Approach without running."
        default:return "Unavailable"
        }
    }
    var progress:String{donated ? "Exhibited":lifetime>0 ? "Discovered":"Not discovered"}
}
struct NativeFieldGuide{
    let day:UInt32
    let discovered:UInt32
    let exhibited:UInt32
    let entries:[NativeFieldGuideEntry]
    static func read(_ island:IslandSession)->Self?{
        var words=[UInt32](repeating:0,count:28)
        guard island.fillNatureReview(&words) else{return nil}
        let entries=(0..<5).map{i in
            let offset=3+i*5
            return NativeFieldGuideEntry(id:words[offset],lifetime:words[offset+1],held:words[offset+2],stored:words[offset+3],donated:words[offset+4] != 0)
        }
        return Self(day:words[0],discovered:words[1],exhibited:words[2],entries:entries)
    }
}

/// Read-only original pose preview presentation. The native Rust session
/// rechecks the reviewed pose and requested candidate at apply time.
struct NativeRugPoseMenu{
    let width:Int
    let depth:Int
    let expected:UInt32
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:7)
        guard island.fillRugPose(&f),f[0]==1,f[1]>0,f[2]==1,(6...8).contains(f[3]),(5...7).contains(f[4]) else{return nil}
        return Self(width:Int(f[3]),depth:Int(f[4]),expected:f[5])
    }
    private func position(_ code:UInt32)->(Int,Int,Bool)?{
        if code==1{return nil}
        if code==0{return ((width-4)/2,1,false)}
        guard (2...129).contains(code) else{return nil}
        let n=Int(code-2)
        return (n%8,n/8%8,n>=64)
    }
    func moved(_ code:UInt32,_ dx:Int,_ dz:Int,rotate:Bool=false)->UInt32{
        let (x,z,old)=position(code) ?? ((width-4)/2,1,false)
        let turned=old != rotate
        let w:Int=turned ? 3:4
        let d:Int=turned ? 4:3
        let column:Int=max(0,min(width-w,x+dx))
        let row:Int=max(0,min(depth-1-d,z+dz))
        let orientation:Int=turned ? 64:0
        return UInt32(2+column+8*row+orientation)
    }
    func detail(_ code:UInt32)->String{
        guard let (x,z,turned)=position(code) else{return "Rug stowed"}
        return "Column "+String(x+1)+", row "+String(z+1)+" • "+(turned ? "3 × 4 • Rotated":"4 × 3 • Straight")
    }
    func grid(_ code:UInt32)->String{
        let pose=position(code)
        return (0..<depth).map{z in
            (0..<width).map{x -> String in
                if z==depth-1{return "D"}
                if let (px,pz,turn)=pose,(px..<px+(turn ? 3:4)).contains(x),(pz..<pz+(turn ? 4:3)).contains(z){return "R"}
                return "·"
            }.joined(separator:" ")
        }.joined(separator:"\n")
    }
}

struct NativeTablePoseMenu{
    let width:Int
    let depth:Int
    let expected:UInt32
    let low:UInt32
    let high:UInt32
    let canStow:Bool
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:7)
        guard island.fillTableReview(&f),f[0]==1,f[1]==1,f[4]>0,(6...8).contains(f[2]),(5...7).contains(f[3]) else{return nil}
        return Self(width:Int(f[2]),depth:Int(f[3]),expected:f[4],low:f[5],high:f[6],canStow:island.previewTable(expected:f[4],desired:1)==1)
    }
    func ready(_ code:UInt32)->Bool{
        if code==1{return canStow}
        guard (2...65).contains(code) else{return false}
        let i=code-2
        return i<32 ? (low>>i)&1==1:(high>>(i-32))&1==1
    }
    func label(_ code:UInt32)->String{
        guard code>=2 else{return canStow ? "Side table stowed" : "Move or stow the window seat first."}
        return "Column "+String((code-2)%8+1)+", row "+String((code-2)/8+1)
    }
}

struct NativeSeatPoseMenu{
    let width:Int,depth:Int
    let expected:UInt32,horizontalLow:UInt32,horizontalHigh:UInt32,verticalLow:UInt32,verticalHigh:UInt32
    let canStow:Bool
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:9)
        guard island.fillSeatReview(&f),f[0]==1,f[1]==1,(1...129).contains(f[4]),(6...8).contains(f[2]),(5...7).contains(f[3]) else{return nil}
        return Self(width:Int(f[2]),depth:Int(f[3]),expected:f[4],horizontalLow:f[5],horizontalHigh:f[6],verticalLow:f[7],verticalHigh:f[8],canStow:island.previewSeat(expected:f[4],desired:1)==1)
    }
    func ready(_ code:UInt32)->Bool{
        if code==1{return canStow}
        guard (2...129).contains(code) else{return false}
        let n=code-2,i=n%64
        let word=n>=64 ? (i<32 ? verticalLow:verticalHigh):(i<32 ? horizontalLow:horizontalHigh)
        return (word>>(i%32))&1==1
    }
    func label(_ code:UInt32)->String{
        if code==1{return canStow ? "Window seat stowed" : "Move or stow the side table first."}
        return "Column "+String((code-2)%8+1)+", row "+String(((code-2)/8)%8+1)+(code>=66 ? " · vertical":" · horizontal")
    }
}

struct NativeMarketMenu{
    let open:Bool
    let slot:UInt32,side:UInt32,price:UInt32,held:UInt32,limit:UInt32
    let balance:UInt64,spoiled:UInt64
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt64](repeating:0,count:9)
        guard island.fillMarketReview(&f),f[0]==1,f[1]<=1,f[2]<=UInt64(UInt32.max),f[3]<=2,f[4]<=220,f[5]<=20,f[6]<=20 else{return nil}
        return Self(open:f[1]==1,slot:UInt32(f[2]),side:UInt32(f[3]),price:UInt32(f[4]),held:UInt32(f[5]),limit:UInt32(f[6]),balance:f[7],spoiled:f[8])
    }
    var summary:String{"\(held) held · \(spoiled) spoiled · \(balance) coins"}
    var detail:String{open ? (side==1 ? "Buy":"Sell")+" · "+String(price)+" island coins per basket · up to "+String(limit):"Market closed or face the cottage counter."}
    func total(_ amount:UInt32)->String{(side==1 ? "Total cost: ":"Total proceeds: ")+String(UInt64(amount)*UInt64(price))+" island coins"}
}

struct NativeCultivarMenu{
    static let names=["Coral","Cream","Violet","Seaglass"]
    let mask:UInt32,x:UInt32,z:UInt32
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:5)
        guard island.fillCultivarReview(&f),f[0]==1,f[1]==1,(3...15).contains(f[2]),f[3]<32,f[4]<32 else{return nil}
        return Self(mask:f[2],x:f[3],z:f[4])
    }
    func ready(_ design:UInt32)->Bool{design<4&&(mask&(1<<design)) != 0}
}

struct NativeRoofMenu{
    static let names=["Clay","Seaglass","Juniper","Dusk plum"]
    let expected:UInt32
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:3)
        guard island.fillRoofReview(&f),f[0]==1,f[1]==1,f[2]<4 else{return nil}
        return Self(expected:f[2])
    }
    func canApply(_ design:UInt32)->Bool{design<4&&design != expected}
}

struct NativeCareMenu{
    static let names=["","Gather a tree branch","Catch a fish","Gather a stone","Gather a piece of wood","Catch an insect"]
    let day:UInt32,kind:UInt32,shells:UInt32,greeted:UInt32,activity:UInt32,claimed:Bool,rewards:UInt32
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:8)
        guard island.fillCareReview(&f),f[0]==1,f[2]<6,f[3]<3,f[4]<2,f[5]<2,f[6]<2 else{return nil}
        return Self(day:f[1],kind:f[2],shells:f[3],greeted:f[4],activity:f[5],claimed:f[6]==1,rewards:f[7])
    }
    var ready:Bool{kind != 0&&shells==2&&greeted==1&&activity==1 && !claimed}
    var detail:String{
        if kind==0{return "Next goals arrive at 5 AM."}
        return "Island day "+String(day)+" • resets at 5 AM"
    }
}

struct NativeFenceMenu{
    static let names=["Lift fence","East–west fence","North–south fence"]
    static let feedback=["No change","Ready to place or rotate","Ready to lift","Tile blocked","No free segments","Target changed","Would disconnect reachable land","Invalid direction"]
    let target:UInt32,expected:UInt32,stock:UInt32
    let review:[UInt32]
    static func read(_ island:IslandSession)->Self?{
        var f=[UInt32](repeating:0,count:7)
        guard island.fillFenceReview(&f),f[0]==1,(1...1024).contains(f[1]),f[2]<3,f[3]<9,f[4]<8,f[5]<8,f[6]<8 else{return nil}
        return Self(target:f[1],expected:f[2],stock:f[3],review:Array(f[4...6]))
    }
    func canApply(_ design:UInt32)->Bool{design<3&&(review[Int(design)]==1||review[Int(design)]==2)}
    func detail(_ design:UInt32)->String{
        guard design<3 else{return Self.feedback[7]}
        return Self.feedback[Int(review[Int(design)])]
    }
}


struct NativeNatureRow:Identifiable{
    let id:UInt32
    let name:String
    let found:UInt32
    let held:UInt32
    let stored:UInt32
    let exhibited:Bool
    let window:String
    let active:Bool
    var state:String{exhibited ? "Displayed" : found>0 ? "Discovered" : "Not yet discovered"}
}
struct NativeWeatherSlot:Identifiable{
    let day:UInt32,minute:UInt32,condition:UInt32
    var id:UInt64{UInt64(day)*1440+UInt64(minute)}
    var label:String{
        let date=String(format:"%08u",day)
        let names=["Clear","Cloudy","Rain","Snow"]
        return String(date.prefix(4))+"-"+String(date.dropFirst(4).prefix(2))+"-"+String(date.suffix(2))+" "+String(format:"%02u:00",minute/60)+" · "+names[Int(condition)]
    }
    static func read(_ island:IslandSession)->[NativeWeatherSlot]?{
        var values=[UInt32](repeating:0,count:6)
        guard island.fillWeatherOutlook(&values) else{return nil}
        var rows:[NativeWeatherSlot]=[]
        for i in 0..<2{
            let day=values[i*3],minute=values[i*3+1],condition=values[i*3+2]
            if day==UInt32.max && minute==UInt32.max && condition==UInt32.max{continue}
            guard (10101...99991231).contains(day),minute<=1260,minute%180==0,condition<4 else{return nil}
            rows.append(NativeWeatherSlot(day:day,minute:minute,condition:condition))
        }
        return rows
    }
}
struct NativeIslandEventSlot:Identifiable{
    let id:Int
    let day:UInt32,opens:UInt32,closes:UInt32
    let active:Bool,unlocked:Bool
    var label:String{
        let name=["Tideglass Trail","Northlight Catch Day"][id]
        let value=String(format:"%08u",day)
        let date=String(value.prefix(4))+"-"+String(value.dropFirst(4).prefix(2))+"-"+String(value.suffix(2))
        let times=String(format:"%02u:%02u–%02u:%02u",opens/60,opens%60,closes/60,closes%60)
        let state=active ? " · Open now" : unlocked ? "" : " · Build Northlight pier first"
        return name+" · "+date+" "+times+state
    }
    static func read(_ island:IslandSession)->[NativeIslandEventSlot]?{
        var values=[UInt32](repeating:0,count:10)
        guard island.fillIslandEvents(&values) else{return nil}
        var rows:[NativeIslandEventSlot]=[]
        for index in 0..<2{
            let i=index*5,day=values[index*5],opens=values[index*5+1],closes=values[index*5+2]
            let active=values[i+3],unlocked=values[i+4]
            if values[i..<i+5].allSatisfy({$0==UInt32.max}){continue}
            guard (10101...99991231).contains(day),opens<closes,closes<=1440,active<=1,unlocked<=1 else{return nil}
            rows.append(NativeIslandEventSlot(id:index,day:day,opens:opens,closes:closes,active:active==1,unlocked:unlocked==1))
        }
        return rows
    }
}
struct NativeNatureMenu{
    let rows:[NativeNatureRow]
    let outlook:[NativeWeatherSlot]
    let events:[NativeIslandEventSlot]
    var summary:String{"\(rows.filter{$0.exhibited}.count) / \(rows.count) exhibits · \(rows.filter{$0.found>0}.count) discovered"}
    static func read(_ island:IslandSession)->NativeNatureMenu?{
        var f=[UInt32](repeating:0,count:20)
        guard island.fillCollectionReview(&f),f[0]==1,f[1]&63==f[1],let mask=island.wildlifeMask() else{return nil}
        let ids:[UInt32]=[4,5,10,12,13,20]
        let names=["Silverfin","Moonstripe","Fossil","Cedarwing","Amber lantern moth","Copperwake"]
        var rows:[NativeNatureRow]=[]
        for i in ids.indices{
            let exhibited=(f[1]&(UInt32(1)<<i)) != 0
            guard let window=island.wildlifeText(index:UInt32(i),part:1) else{return nil}
            let active=(mask&(UInt32(1)<<i)) != 0
            rows.append(NativeNatureRow(id:ids[i],name:names[i],found:f[2+i],held:f[8+i],stored:f[14+i],exhibited:exhibited,window:window,active:active))
        }
        guard let outlook=NativeWeatherSlot.read(island),let events=NativeIslandEventSlot.read(island) else{return nil}
        return NativeNatureMenu(rows:rows,outlook:outlook,events:events)
    }
}


struct NativeMailCard:Identifiable{
    let day:UInt32,kind:UInt32
    let read:Bool
    let text:String
    var id:UInt32{day}
    var sender:String{kind<7 ? "Alder Finch" : "Mira Sedge"}
    var date:String{
        let value=String(format:"%08u",day)
        return String(value.prefix(4))+"-"+String(value.dropFirst(4).prefix(2))+"-"+String(value.suffix(2))
    }
}
struct NativeMailMenu{
    let available:Bool
    let unread:UInt32
    let cards:[NativeMailCard]
    static func read(_ island:IslandSession)->NativeMailMenu?{
        var fields=[UInt32](repeating:0,count:18)
        guard island.fillMailReview(&fields),fields[0]==1,fields[1]<=1,fields[3]<=7,fields[2]<=fields[3] else{return nil}
        var cards:[NativeMailCard]=[]
        for index in 0..<Int(fields[3]){
            let day=fields[4+index*2],code=fields[5+index*2],kind=code&127
            guard (10101...99991231).contains(day),(1...12).contains(kind),code<=140,let text=island.mailText(kind) else{return nil}
            cards.append(NativeMailCard(day:day,kind:kind,read:(code&128) != 0,text:text))
        }
        guard cards.filter({!$0.read}).count==Int(fields[2]) else{return nil}
        return NativeMailMenu(available:fields[1]==1,unread:fields[2],cards:cards)
    }
}


struct NativeTrailShore:Identifiable{
    let id:UInt32
    let name:String
    let x:UInt32,z:UInt32
    let stamped:Bool,standing:Bool
    var label:String{"\(name) · Column \(x+1), row \(z+1)"}
    var state:String{stamped ? "Stamped" : "Not stamped"}
}
struct NativeTrailMenu{
    let day:UInt32,station:UInt32,visits:UInt32,badges:UInt32,completed:UInt32
    let shores:[NativeTrailShore]
    var canStamp:Bool{day != 0 && (1...4).contains(station) && visits & (1<<(station-1))==0}
    var detail:String{
        if day==0{return "Closed until Saturday."}
        if visits==15{return "Trail complete!"}
        if station>0{return "Standing at "+shores[Int(station-1)].name+"."}
        return "Walk to a shore inlay."
    }
    var completedLabel:String{"\(completed) completed trails"}
    var keepsakeLabels:[String]{
        ["Winter","Spring","Summer","Autumn"].enumerated().map{i,name in
            name+": "+(badges & (UInt32(1)<<i) != 0 ? "Collected" : "Not yet earned")
        }
    }
    static func read(_ island:IslandSession)->NativeTrailMenu?{
        var f=[UInt32](repeating:0,count:5)
        guard island.fillTrailReview(&f),f[1]<=4,f[2]<=15,f[3]<=15 else{return nil}
        var shores:[NativeTrailShore]=[]
        for code in UInt32(1)...4{
            let tile=island.trailTile(station:code)
            guard (1...1024).contains(tile),let name=island.trailText(station:code) else{return nil}
            let stamped=f[2] & (UInt32(1)<<(code-1)) != 0
            shores.append(NativeTrailShore(id:code,name:name,x:(tile-1)%32,z:(tile-1)/32,stamped:stamped,standing:f[1]==code))
        }
        return NativeTrailMenu(day:f[0],station:f[1],visits:f[2],badges:f[3],completed:f[4],shores:shores)
    }
}

struct NativeAppearanceOption{
    let name:String
    let color:UInt32?
}
struct NativeAppearanceMenu{
    let code:UInt32
    let available:Bool
    let groups:[[NativeAppearanceOption]]
    func selected(_ group:Int)->Int{Int((code >> [0,3,6,8][group]) & [7,7,3,3][group])}
    func desired(_ indices:[Int])->UInt32?{
        guard indices.count==4,indices.indices.allSatisfy({groups[$0].indices.contains(indices[$0])}) else{return nil}
        return UInt32(indices[0]) | (UInt32(indices[1])<<3) | (UInt32(indices[2])<<6) | (UInt32(indices[3])<<8)
    }
    static func read(_ island:IslandSession)->NativeAppearanceMenu?{
        var f=[UInt32](repeating:0,count:2)
        guard island.fillAppearanceReview(&f),f[0]<=1023,f[1]<=1 else{return nil}
        var groups:[[NativeAppearanceOption]]=[]
        for (group,count) in [5,5,3,4].enumerated(){
            var options:[NativeAppearanceOption]=[]
            for i in 0..<count{
                guard let name=island.appearanceText(group:UInt32(group),index:UInt32(i)) else{return nil}
                var color:UInt32?
                if group<3{
                    guard let value=island.appearancePalette(code:UInt32(i)<<[0,3,6][group],index:UInt32(group)) else{return nil}
                    color=value
                }
                options.append(NativeAppearanceOption(name:name,color:color))
            }
            groups.append(options)
        }
        let menu=NativeAppearanceMenu(code:f[0],available:f[1]==1,groups:groups)
        guard menu.desired((0..<4).map{menu.selected($0)})==f[0] else{return nil}
        return menu
    }
}

struct NativeFlourishingMeasure:Identifiable{
    let id:UInt32
    let title:String
    let score:UInt32
    let suggestion:String
    var points:String{"\(score) / 20"}
}
struct NativeFlourishingMenu{
    let rating:UInt32,total:UInt32
    let measures:[NativeFlourishingMeasure]
    var detail:String{"\(rating) / 5 stars · \(total) / 100 points"}
    static func read(_ island:IslandSession)->NativeFlourishingMenu?{
        var f=[UInt32](repeating:0,count:8)
        guard island.fillIslandReview(&f),f[0]==1,f[2]<=100,f[1]==min(5,f[2]/20+1) else{return nil}
        let scores=Array(f[3...7])
        guard scores.allSatisfy({$0<=20}),scores.reduce(0,+)==f[2] else{return nil}
        var measures:[NativeFlourishingMeasure]=[]
        for (index,score) in scores.enumerated(){
            guard let title=island.islandReviewText(index:UInt32(index),part:0),
                  let suggestion=island.islandReviewText(index:UInt32(index),part:1) else{return nil}
            measures.append(NativeFlourishingMeasure(id:UInt32(index),title:title,score:score,suggestion:score==20 ? "Flourishing!" : suggestion))
        }
        return NativeFlourishingMenu(rating:f[1],total:f[2],measures:measures)
    }
}

struct NativeCatchDayMenu{
    let day:UInt32,onPier:Bool,caught:UInt32,claimed:Bool,pennants:UInt32,completed:UInt32
    var canClaim:Bool{day != 0&&onPier&&caught==3 && !claimed}
    var status:String{
        if day==0{return "Closed. Third Sunday monthly, 8 AM–5 PM."}
        if claimed{return "Reward claimed."}
        return onPier ? "Catch Day is open at the pier!" : "Walk onto Northlight pier."
    }
    var progress:String{"\(caught) / 3 fish landed"}
    var completedLabel:String{"\(completed) completed catch days"}
    var pennantLabels:[String]{
        ["Winter","Spring","Summer","Autumn"].enumerated().map{i,name in
            name+" pennant: "+(pennants & (UInt32(1)<<i) != 0 ? "Collected":"Not yet earned")
        }
    }
    static func read(_ island:IslandSession)->NativeCatchDayMenu?{
        var f=[UInt32](repeating:0,count:6)
        guard island.fillCatchDayReview(&f),f[1]<=1,f[2]<=3,f[3]<=1,f[4]<=15 else{return nil}
        return NativeCatchDayMenu(day:f[0],onPier:f[1]==1,caught:f[2],claimed:f[3]==1,pennants:f[4],completed:f[5])
    }
}

struct NativeSnackPocketChoice:Identifiable{
    let index:Int,expected:UInt32,eat:Bool,label:String
    var id:Int{index*2+(eat ? 1:0)}
}
struct NativeSnackPocketMenu{
    let charges:UInt32,slots:[UInt32],choices:[NativeSnackPocketChoice]
    var title:String{"Pockets · Landscaping \(charges)/3"}
    static func decode(_ words:[UInt32])->NativeSnackPocketMenu?{
        guard words.count>=34,words[0]==1,words[1]<=3,words[3]<=4 else{return nil}
        let names=["","Shell","Twig","Fishing rod","Silverfin","Moonstripe","Dawnbell","Watering can","Sunpear","Shovel","Fossil","Net","Cedarwing","Amber lantern moth","Potted sapling","Cedar bench","Stone","Axe","Wood","Coastal lantern","Copperwake"]
        let slots=Array(words[4..<34]);var choices:[NativeSnackPocketChoice]=[];var fruit:UInt32=0
        for (index,word) in slots.enumerated() where word != 0{
            let kind=Int(word&65535),count=word>>16
            guard kind>0,kind<names.count,count>0 else{return nil}
            let name=kind==14&&words[3]==4 ? "Potted adult tree":names[kind]
            let title=kind==8 ? "Plant sunpear ×\(count)":kind==20 ? "Release copperwake at shore":kind==14 ? "Replant "+name:name+" ×\(count)"
            choices.append(NativeSnackPocketChoice(index:index,expected:word,eat:false,label:title))
            if kind==8{
                fruit+=count
                if words[1]<3{choices.append(NativeSnackPocketChoice(index:index,expected:word,eat:true,label:"Eat a sunpear · +1 landscaping charge"))}
            }
        }
        guard fruit==words[2] else{return nil}
        return NativeSnackPocketMenu(charges:words[1],slots:slots,choices:choices)
    }
    static func read(_ island:IslandSession)->NativeSnackPocketMenu?{
        var words=[UInt32](repeating:0,count:34)
        guard island.fillSnackReview(&words) else{return nil}
        return decode(words)
    }
}

struct NativeToolRingOption:Identifiable{
    let id:UInt32,name:String,owned:Bool,active:Bool
}
struct NativeToolRingMenu{
    let expected:UInt32,options:[NativeToolRingOption]
    static func decode(_ words:[UInt32])->NativeToolRingMenu?{
        guard words.count>=4,words[0]==1,words[3]==0,(words[1]<=5||words[1]==256),words[2]<=63,words[2]&1 != 0 else{return nil}
        let state=words[1],mask=words[2]
        if state<6&&mask&(1<<state)==0{return nil}
        let titles=["Hands","Twig rod","Watering can","Twig shovel","Twig net","Stone axe"]
        return NativeToolRingMenu(expected:state,options:titles.enumerated().map{i,title in
            let id=UInt32(i)
            return NativeToolRingOption(id:id,name:title,owned:mask&(1<<id) != 0,active:id==state)
        })
    }
    static func read(_ island:IslandSession)->NativeToolRingMenu?{
        var words=[UInt32](repeating:0,count:4)
        guard island.fillToolRing(&words) else{return nil}
        return decode(words)
    }
}
