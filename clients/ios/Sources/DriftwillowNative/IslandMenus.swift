import Foundation

enum IslandUtility:String,Identifiable {
    case workbench="Workbench", improvements="Improvements", landscape="Landscape", trade="Cottage counter", milestones="Island journal"
    var id:String{rawValue}
}
struct NativeMenuChoice:Identifiable {
    let id:UInt32
    let title:String
    let detail:String
    let ready:Bool
    var quote:UInt32=0
}
/// Presentation-only quotes and journal rows built from the same live native session.
enum IslandMenus {
    static func improvementLabel(_ id:UInt32)->String{
        ["Cedar bench","Cottage expansion","Decor palettes","Landscape permit","Wardrobe","Pocket expansion","Invite Mira"][Int(id)]
    }
    static func improvementStatus(_ id:UInt32,_ code:UInt32)->String{
        switch code{
        case 1:return "Ready"
        case 2:return "Face the cottage counter"
        case 3:return "Already owned"
        case 4:return id==6 ? "No suitable site" : id>=4 ? "Need more island stamps" : "Need more coins"
        case 5:return id==6 ? "Expand your cottage first" : "Pockets full"
        default:return "Unavailable"
        }
    }
    static var saleNames:[String]{
        ["Shells","Silverfin","Moonstripe","Dawnbells","Sunpears","Fossils","Cedarwings","Amber lantern moths","Stones","Wood"]
    }
    static var milestoneNames:[String]{
        ["Shore Walker","Patient Angler","Garden Keeper","Orchard Planter","Collection Maker","Room to Grow","Good Neighbor","Stone Gatherer","Timber Tender","Helping Hand"]
    }
    static func donationStatus(_ code:UInt32)->String {
        switch code{case 1:return "Ready to donate";case 2:return "Face the cottage counter";case 3:return "No retained specimen";case 4:return "Already exhibited";case 5:return "Island ledger unavailable";default:return "Donation unavailable"}
    }
    static func saleStatus(_ code:UInt32)->String {
        switch code{case 2:return "Face the cottage counter.";case 3:return "No retained finds of this kind.";case 4:return "Island ledger unavailable.";case 6:return "Your quote changed. Review again.";default:return "Sale unavailable."}
    }
    static func choices(_ selected:IslandUtility,_ island:IslandSession)->[NativeMenuChoice]?{
        var rows:[NativeMenuChoice]=[]
        switch selected{
        case .workbench:
            let recipes:[(UInt32,String)]=[(3,"Fishing rod"),(7,"Watering can"),(9,"Shovel"),(11,"Net"),(17,"Axe"),(19,"Coastal lantern")]
            rows=recipes.map{id,name in
                let code=island.recipePreview(id) ?? 0
                let detail=["Unavailable","Ready to craft","Already owned","Missing ingredients","Face the cottage workbench","Pockets full"]
                return NativeMenuChoice(id:id,title:name,detail:Int(code)<detail.count ? detail[Int(code)] : "Unavailable",ready:code==1)
            }
        case .improvements:
            rows=(0...6).map{index in
                let id=UInt32(index),cost=island.improvementCost(UInt32(index)) ?? 0
                let code=island.improvementPreview(id) ?? 0
                let price=id==6 ? "Free" : String(cost)+(id<4 ? " coins" : " island stamps")
                return NativeMenuChoice(id:id,title:improvementLabel(id),detail:price+" • "+improvementStatus(id,code),ready:code==1)
            }
        case .trade:
            guard let counter=island.donationPreview(4),counter != 2 else{return nil}
            rows=saleNames.enumerated().map{index,name in
                let id=UInt32(index),quote=island.saleQuote(UInt32(index)) ?? 0
                return NativeMenuChoice(id:id,title:"Sell "+name,detail:quote>0 ? String(quote)+" coins for all retained" : "None retained",ready:quote>0,quote:quote)
            }
            let specimens:[(UInt32,String)]=[(4,"Silverfin"),(5,"Moonstripe"),(10,"Fossil"),(12,"Cedarwing"),(13,"Amber lantern moth")]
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
