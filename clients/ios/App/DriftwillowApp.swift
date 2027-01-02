import SwiftUI
import MetalKit
import UniformTypeIdentifiers

struct NativeBackupDocument:FileDocument{
    static var readableContentTypes:[UTType]{[.plainText]}
    let data:Data
    init(data:Data){self.data=data}
    init(configuration:ReadConfiguration)throws{
        guard let input=configuration.file.regularFileContents,let data=NativeBackup.normalize(input) else{
            throw CocoaError(.fileReadCorruptFile)
        }
        self.data=data
    }
    func fileWrapper(configuration:WriteConfiguration)throws->FileWrapper{
        FileWrapper(regularFileWithContents:data)
    }
}
@MainActor
struct NativeIslandView:UIViewRepresentable {
    let model:IslandModel
    final class Coordinator { var renderer:IslandMetalRenderer? }
    func makeCoordinator()->Coordinator{Coordinator()}
    func makeUIView(context:Context)->MTKView{
        let view=MTKView(frame:.zero,device:MTLCreateSystemDefaultDevice())
        view.colorPixelFormat = .bgra8Unorm
        view.depthStencilPixelFormat = .depth32Float
        view.framebufferOnly=true
        context.coordinator.renderer=IslandMetalRenderer(view:view,model:model)
        return view
    }
    func updateUIView(_ view:MTKView,context:Context){}
    static func dismantleUIView(_ view:MTKView,coordinator:Coordinator){
        coordinator.renderer?.stop()
        view.delegate=nil
        coordinator.renderer=nil
    }
}
@MainActor
struct HoldControl:View {
    let title:String
    let action:@MainActor (Bool)->Void
    @State private var held=false
    var body:some View{
        Text(title).font(.headline).padding(.vertical,12).frame(maxWidth:.infinity)
            .background(held ? Color(red:0.52,green:0.72,blue:0.51) : Color(red:0.94,green:0.90,blue:0.72))
            .foregroundStyle(Color(red:0.13,green:0.26,blue:0.22))
            .clipShape(RoundedRectangle(cornerRadius:10))
            .gesture(DragGesture(minimumDistance:0).onChanged{_ in
                if !held{held=true;action(true)}
            }.onEnded{_ in held=false;action(false)})
            .accessibilityAddTraits(.isButton)
            .accessibilityAction{action(true);Task{@MainActor in try? await Task.sleep(for:.milliseconds(100));action(false)}}
            .onDisappear{if held{held=false;action(false)}}
    }
}
@MainActor
struct NativeChestTransferView:View{
    let row:NativeChestRow
    let transfer:@MainActor (NativeChestRow, Int, Bool) -> Void
    @State private var deposit:Bool
    @State private var amount=1
    private var depositMax:Int{Int(row.depositMax)}
    private var withdrawMax:Int{Int(row.withdrawMax)}
    private var maximum:Int{max(1,deposit ? depositMax : withdrawMax)}
    private var heldLabel:String{"Held "+String(row.held)+" • Stored "+String(row.stored)}
    private var amountLabel:String{"Quantity "+String(amount)}
    private var transferLabel:String{"Transfer "+String(amount)+" × "+row.name}
    init(row:NativeChestRow,transfer:@escaping @MainActor (NativeChestRow, Int, Bool) -> Void){
        self.row=row;self.transfer=transfer
        _deposit=State(initialValue:row.depositMax>0)
    }
    var body:some View{
        Form{
            Text(heldLabel)
            Picker("Transfer direction",selection:$deposit){
                Text("Deposit").tag(true).disabled(depositMax==0)
                Text("Withdraw").tag(false).disabled(withdrawMax==0)
            }.pickerStyle(.segmented)
            Stepper(amountLabel,value:$amount,in:1...maximum)
                .onChange(of:deposit){_,_ in amount=min(amount,maximum)}
            Button("Select maximum ("+String(maximum)+")"){amount=maximum}
                .disabled((deposit ? depositMax : withdrawMax)==0)
            Button(transferLabel){transfer(row,amount,deposit)}
                .disabled((deposit ? depositMax : withdrawMax)==0 || amount>maximum)
        }.navigationTitle(row.name)
    }
}
@MainActor
struct NativeChestView:View{
    let menu:NativeChestMenu
    let transfer:@MainActor (NativeChestRow, Int, Bool) -> Void
    private func countLabel(_ row:NativeChestRow)->String{"Held "+String(row.held)+" • Stored "+String(row.stored)}
    var body:some View{
        List(menu.rows){row in
            NavigationLink{
                NativeChestTransferView(row:row,transfer:transfer)
            }label:{
                VStack(alignment:.leading){
                    Text(row.name)
                    Text(countLabel(row)).font(.caption).foregroundStyle(.secondary)
                }
            }.disabled(row.depositMax==0 && row.withdrawMax==0)
        }
        .navigationTitle("Home chest "+String(menu.total)+"/"+String(menu.capacity))
    }
}
@MainActor
private struct NativeAtlasView:View{
    let atlas:NativeAtlasSnapshot
    @State private var selected:Int
    @State private var pocketDetail:String?
    init(atlas:NativeAtlasSnapshot){
        self.atlas=atlas
        _selected=State(initialValue:atlas.playerTile)
    }
    private var caption:String{pocketDetail ?? NativeAtlasSnapshot.describe(selected,atlas.tiles[selected])}
    private func color(_ rgb:UInt32)->Color{
        Color(red:Double((rgb>>16)&255)/255,green:Double((rgb>>8)&255)/255,blue:Double(rgb&255)/255)
    }
    private func choose(_ index:Int){selected=min(1023,max(0,index));pocketDetail=nil}
    private var map:some View{
        Canvas{context,size in
            let step=min(size.width,size.height)/32
            for (index,word) in atlas.tiles.enumerated(){
                let rect=CGRect(x:CGFloat(index%32)*step,y:CGFloat(index/32)*step,width:step,height:step)
                context.fill(Path(rect),with:.color(color(NativeAtlasSnapshot.rgb(word))))
            }
            var grid=Path()
            for n in [8,16,24] {
                let p=CGFloat(n)*step
                grid.move(to:CGPoint(x:p,y:0));grid.addLine(to:CGPoint(x:p,y:step*32))
                grid.move(to:CGPoint(x:0,y:p));grid.addLine(to:CGPoint(x:step*32,y:p))
            }
            context.stroke(grid,with:.color(.black.opacity(0.25)),lineWidth:1)
            let x=CGFloat(atlas.x)*step/1000,z=CGFloat(atlas.z)*step/1000,r=max(4,step/2)
            context.fill(Path(ellipseIn:CGRect(x:x-r,y:z-r,width:2*r,height:2*r)),with:.color(color(0xb86542)))
            let selection=CGRect(x:CGFloat(selected%32)*step,y:CGFloat(selected/32)*step,width:step,height:step)
            context.stroke(Path(selection),with:.color(.white),lineWidth:2)
        }
        .aspectRatio(1,contentMode:.fit)
    }
    private var interactiveMap:some View{
        // SpatialTapGesture normalizes using the actual square bounds, not screen dimensions.
        GeometryReader{geometry in
            map.gesture(SpatialTapGesture().onEnded{value in
                let side=min(geometry.size.width,geometry.size.height)
                if side>0{
                    let col=min(31,max(0,Int(value.location.x*32/side)))
                    let row=min(31,max(0,Int(value.location.y*32/side)))
                    choose(row*32+col)
                }
            })
        }.aspectRatio(1,contentMode:.fit)
        .accessibilityLabel("North-up island map")
        .accessibilityValue(caption)
    }
    var body:some View{
        ScrollView{
            VStack(alignment:.leading,spacing:12){
                Text(atlas.indoors ? "North ↑ • At home":"North ↑ • You are in "+NativeAtlasSnapshot.sector(atlas.playerTile))
                interactiveMap
                Text(caption).font(.headline)
                HStack{
                    Button("←"){choose(NativeAtlasSnapshot.shifted(selected,-1,0))}.accessibilityLabel("Select west")
                    Button("↑"){choose(NativeAtlasSnapshot.shifted(selected,0,-1))}.accessibilityLabel("Select north")
                    Button("↓"){choose(NativeAtlasSnapshot.shifted(selected,0,1))}.accessibilityLabel("Select south")
                    Button("→"){choose(NativeAtlasSnapshot.shifted(selected,1,0))}.accessibilityLabel("Select east")
                    Button("You"){choose(atlas.playerTile)}
                }.buttonStyle(.bordered)
                Text(String(atlas.paths)+" path tiles • "+String(atlas.trees)+" planted trees").font(.caption)
                ForEach(atlas.landmarks){place in
                    Button{
                        if let tile=place.tile{choose(tile)}else{pocketDetail=place.detail}
                    }label:{
                        VStack(alignment:.leading){Text(place.name);Text(place.detail).font(.caption).foregroundStyle(.secondary)}
                    }.buttonStyle(.bordered)
                }
            }.padding()
        }.navigationTitle("Island atlas")
    }
}
@MainActor
private struct NativeFieldGuideView:View{
    let guide:NativeFieldGuide
    var body:some View{
        List{
            Section{
                Text(String(guide.discovered)+"/5 discovered • "+String(guide.exhibited)+"/5 exhibited")
            }
            ForEach(guide.entries){entry in
                Section(entry.name){
                    Text(entry.progress).font(.headline)
                    Text(entry.habitat)
                    Text("Lifetime: "+String(entry.lifetime)+" • Pockets: "+String(entry.held)+" • Chest: "+String(entry.stored))
                        .font(.caption).foregroundStyle(.secondary)
                }
            }
        }.navigationTitle("Field guide")
    }
}
@MainActor
private struct NativeRugArrangementView:View{
    let menu:NativeRugPoseMenu
    let apply:@MainActor (UInt32)->Void
    @State private var candidate:UInt32
    init(menu:NativeRugPoseMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply;_candidate=State(initialValue:menu.expected)
    }
    var body:some View{
        ScrollView{
            VStack(alignment:.leading,spacing:12){
                Text(menu.grid(candidate)).font(.system(.title3,design:.monospaced))
                    .accessibilityLabel("Rug floor plan").accessibilityValue(menu.detail(candidate))
                Text(menu.detail(candidate)).font(.headline)
                Text("D is the clear cottage door row. Confirm to keep the change.").font(.caption)
                HStack{
                    Button("West"){candidate=menu.moved(candidate,-1,0)}
                    Button("North"){candidate=menu.moved(candidate,0,-1)}
                    Button("South"){candidate=menu.moved(candidate,0,1)}
                    Button("East"){candidate=menu.moved(candidate,1,0)}
                }.buttonStyle(.bordered)
                Button("Rotate rug"){candidate=menu.moved(candidate,0,0,rotate:true)}.buttonStyle(.bordered)
                Button("Center rug"){candidate=0}.buttonStyle(.bordered)
                Button("Stow rug"){candidate=1}.buttonStyle(.bordered)
                Button("Apply rug arrangement"){apply(candidate)}.buttonStyle(.borderedProminent)
            }.padding()
        }.navigationTitle("Arrange woven rug")
    }
}
@MainActor
private struct NativeFenceView:View{
    let menu:NativeFenceMenu
    let apply:@MainActor (UInt32)->Void
    @State private var desired:UInt32
    init(menu:NativeFenceMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply;_desired=State(initialValue:menu.expected)
    }
    var body:some View{
        List{
            Section("Eight reusable segments"){
                Text(String(menu.stock)+" / 8 in stock")
                Picker("Fence direction",selection:$desired){
                    ForEach(0..<3,id:\.self){i in Text(NativeFenceMenu.names[i]).tag(UInt32(i))}
                }.pickerStyle(.inline)
                Text(menu.detail(desired))
                Button("Apply fence arrangement"){apply(desired)}.disabled(!menu.canApply(desired))
            }
        }.navigationTitle("Cedar fence")
    }
}
@MainActor
private struct NativeCareView:View{
    let menu:NativeCareMenu
    let claim:@MainActor ()->Void
    var body:some View{
        List{
            Section{
                Text(menu.detail)
                if menu.kind != 0 {
                    LabeledContent("Collect two shells",value:String(menu.shells)+" / 2")
                    LabeledContent("Greet Alder Finch",value:String(menu.greeted)+" / 1")
                    LabeledContent(NativeCareMenu.names[Int(menu.kind)],value:String(menu.activity)+" / 1")
                }
                LabeledContent("Daily rewards earned",value:String(menu.rewards))
                Button(menu.claimed ? "Reward claimed":"Claim 40 coins"){claim()}.disabled(!menu.ready)
            }
        }.navigationTitle("Daily island care")
    }
}
@MainActor
private struct NativeRoofView:View{
    let menu:NativeRoofMenu
    let apply:@MainActor (UInt32)->Void
    @State private var desired:UInt32
    init(menu:NativeRoofMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply;_desired=State(initialValue:menu.expected)
    }
    var body:some View{
        List{
            Section("Included with cottage expansion"){
                Picker("Roof finish",selection:$desired){
                    ForEach(0..<4,id:\.self){i in Text(NativeRoofMenu.names[i]).tag(UInt32(i))}
                }.pickerStyle(.inline)
                Button("Apply roof finish"){apply(desired)}.disabled(!menu.canApply(desired))
            }
        }.navigationTitle("Cottage roof")
    }
}
@MainActor
private struct NativeCultivarView:View{
    let menu:NativeCultivarMenu
    let apply:@MainActor (UInt32)->Void
    var body:some View{
        List{
            Section("Garden discovery"){
                Text("Water coral and cream dawnbells within two grid steps of an empty bed. Water the new hybrid sprout to discover and unlock its strain.")
            }
            Section("Choose seeds"){
                ForEach(0..<4,id:\.self){i in
                    let design=UInt32(i),ready=menu.ready(design)
                    Button((ready ? "Plant ":"Discover ")+NativeCultivarMenu.names[i]+" dawnbell"){apply(design)}.disabled(!ready)
                }
            }
        }.navigationTitle("Dawnbell seeds")
    }
}
@MainActor
private struct NativeFlourishingView:View{
    let menu:NativeFlourishingMenu
    var body:some View{
        List{
            Section{Text(menu.detail).font(.headline);Text("Five equally weighted measures. This review does not spend coins or change the island.")}
            ForEach(menu.measures){measure in
                VStack(alignment:.leading,spacing:6){
                    HStack{Text(measure.title).font(.headline);Spacer();Text(measure.points)}
                    ProgressView(value:Double(measure.score),total:20).accessibilityLabel(measure.title)
                    Text(measure.suggestion).font(.caption)
                }
            }
        }.navigationTitle("Island flourishing")
    }
}
@MainActor
private struct NativeAppearanceView:View{
    let menu:NativeAppearanceMenu
    let apply:@MainActor (UInt32)->Void
    @State private var selection:[Int]
    init(menu:NativeAppearanceMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply
        _selection=State(initialValue:(0..<4).map{menu.selected($0)})
    }
    private let labels=["Skin tone","Hair color","Eye color","Hairstyle"]
    private func swatch(_ rgb:UInt32)->Color{
        Color(red:Double((rgb>>16)&255)/255,green:Double((rgb>>8)&255)/255,blue:Double(rgb&255)/255)
    }
    var body:some View{
        List{
            Section{
                Text(menu.available ? "Change your appearance for free. Preview choices before applying." : "Visit your cottage to change appearance.")
            }
            Section("Appearance"){
                ForEach(0..<4,id:\.self){group in
                    Picker(labels[group],selection:$selection[group]){
                        ForEach(menu.groups[group].indices,id:\.self){index in
                            let option=menu.groups[group][index]
                            HStack{
                                if let color=option.color{Circle().fill(swatch(color)).frame(width:18,height:18)}
                                Text(option.name)
                            }.tag(index)
                        }
                    }.disabled(!menu.available)
                }
            }
            Button("Apply appearance"){
                if let desired=menu.desired(selection){apply(desired)}
            }.disabled(!menu.available || menu.desired(selection)==menu.code)
        }.navigationTitle("Explorer appearance")
    }
}
@MainActor
private struct NativeCatchDayView:View{
    let menu:NativeCatchDayMenu
    let claim:@MainActor ()->Void
    var body:some View{
        List{
            Section{
                Text(menu.status)
                Text("Land three fish at Northlight pier on the third Sunday monthly, 8 AM–5 PM. Keep your fish and earn 120 island coins.")
                Text(menu.progress)
                ProgressView(value:Double(menu.caught),total:3)
                Button("Claim 120 coins",action:claim).disabled(!menu.canClaim)
            }
            Section("Seasonal pennants"){
                ForEach(menu.pennantLabels,id:\.self){label in Text(label)}
                Text(menu.completedLabel)
            }
        }.navigationTitle("Northlight Catch Day")
    }
}
@MainActor
private struct NativeTrailView:View{
    let menu:NativeTrailMenu
    let stamp:@MainActor ()->Void
    var body:some View{
        List{
            Section{
                Text("Saturdays 05:00–22:00 · Four shores · No coins or pocket space needed.")
                Text(menu.detail)
                Button("Stamp this shore",action:stamp).disabled(!menu.canStamp)
            }
            Section("Shore stations"){
                ForEach(menu.shores){shore in
                    VStack(alignment:.leading,spacing:4){
                        Text(shore.name).font(.headline)
                        Text(shore.label).font(.caption)
                        Text(shore.state)
                    }
                }
            }
            Section("Seasonal keepsakes"){
                ForEach(menu.keepsakeLabels,id:\.self){label in Text(label)}
                Text(menu.completedLabel)
            }
        }.navigationTitle("Tideglass Trail")
    }
}
@MainActor
private struct NativeMarketView:View{
    let menu:NativeMarketMenu
    let apply:@MainActor (UInt32)->Void
    @State private var amount:UInt32=1
    var body:some View{
        Form{
            Section("Saltroot baskets"){
                Text("Sunday 5 AM–noon buy. Monday–Saturday 8 AM–10 PM sell; a new price at noon. Baskets spoil next Sunday.")
                Text(menu.detail)
                Text(menu.summary)
            }
            if menu.open && menu.limit>0{
                Section("Review quantity"){
                    Stepper("Baskets: \(amount)",value:$amount,in:1...menu.limit)
                    Text(menu.total(amount))
                    Button(menu.side==1 ? "Confirm purchase":"Confirm sale"){apply(amount)}.buttonStyle(.borderedProminent)
                }
            }
        }.navigationTitle("Saltroot market")
    }
}
@MainActor
private struct NativeSeatArrangementView:View{
    let menu:NativeSeatPoseMenu
    let apply:@MainActor (UInt32)->Void
    @State private var candidate:UInt32
    @State private var turned:Bool
    init(menu:NativeSeatPoseMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply;_candidate=State(initialValue:menu.expected);_turned=State(initialValue:menu.expected>=66)
    }
    private func tile(_ x:Int,_ z:Int)->some View{
        let code=UInt32(2+x+8*z)+(turned ? 64:0)
        let n=Int(candidate>=2 ? candidate-2:0),px=n%8,pz=(n/8)%8
        let selected=candidate>=2 && ((x==px && z==pz) || (x==px+(turned ? 0:1) && z==pz+(turned ? 1:0)))
        let ready=menu.ready(code)
        let label=selected ? "S":z==menu.depth-1 ? "D":ready ? "·":"×"
        return Button(label){candidate=code}.disabled(!ready).buttonStyle(.bordered)
            .accessibilityLabel(menu.label(code)+(ready ? "":" blocked")+(selected ? " selected":""))
    }
    var body:some View{
        ScrollView{
            VStack(alignment:.leading,spacing:10){
                Text(menu.label(candidate)+(candidate==1 && menu.ready(candidate) ? (turned ? " · vertical":" · horizontal"):"")).font(.headline)
                Text("Each seat occupies two cells. D is the clear door row. Blocked footprints cannot be applied.").font(.caption)
                Grid(horizontalSpacing:2,verticalSpacing:2){
                    ForEach(0..<menu.depth,id:\.self){z in
                        GridRow{ForEach(0..<menu.width,id:\.self){x in tile(x,z)}}
                    }
                }
                Button("Rotate seat"){
                    turned.toggle()
                    if candidate>=2{candidate=2+(candidate-2)%64+(turned ? 64:0)}
                }.buttonStyle(.bordered)
                Button("Stow window seat"){candidate=1}.buttonStyle(.bordered)
                Button("Apply window seat arrangement"){apply(candidate)}.buttonStyle(.borderedProminent).disabled(!menu.ready(candidate))
            }.padding()
        }.navigationTitle("Arrange window seat")
    }
}
@MainActor
private struct NativeTableArrangementView:View{
    let menu:NativeTablePoseMenu
    let apply:@MainActor (UInt32)->Void
    @State private var candidate:UInt32
    init(menu:NativeTablePoseMenu,apply:@escaping @MainActor (UInt32)->Void){
        self.menu=menu;self.apply=apply;_candidate=State(initialValue:menu.expected)
    }
    private func tile(_ x:Int,_ z:Int)->some View{
        let code=UInt32(2+x+8*z)
        return Button(candidate==code ? "T":z==menu.depth-1 ? "D":menu.ready(code) ? "·":"×"){candidate=code}
            .disabled(!menu.ready(code)).buttonStyle(.bordered)
            .accessibilityLabel(menu.label(code)+(menu.ready(code) ? "":" blocked"))
    }
    var body:some View{
        ScrollView{
            VStack(alignment:.leading,spacing:10){
                Text(menu.label(candidate)+(candidate != 1 && !menu.ready(candidate) ? " · blocked":"")).font(.headline)
                Text("D is the clear door row. Blocked tiles cannot be selected.").font(.caption)
                Grid(horizontalSpacing:2,verticalSpacing:2){
                    ForEach(0..<menu.depth,id:\.self){z in
                        GridRow{ForEach(0..<menu.width,id:\.self){x in tile(x,z)}}
                    }
                }
                Button("Stow side table"){candidate=1}.buttonStyle(.bordered)
                Button("Apply side table arrangement"){apply(candidate)}.buttonStyle(.borderedProminent).disabled(!menu.ready(candidate))
            }.padding()
        }.navigationTitle("Arrange cedar side table")
    }
}
@MainActor
struct IslandContent:View {
    @StateObject private var model=IslandModel()
    @Environment(\.scenePhase) private var phase
    @State private var directions:UInt32=0
    @State private var profile:UInt32=0
    @State private var pendingChoice:NativeMenuChoice?
    @State private var backupDocument:NativeBackupDocument?
    @State private var showBackupExporter=false
    @State private var showBackupImporter=false
    @State private var importToken:UInt64=0

    func direction(_ bit:UInt32,_ pressed:Bool){
        directions=pressed ? directions|bit : directions & ~bit
        let x:Int32=(directions&8 != 0 ? 100:0)-(directions&2 != 0 ? 100:0)
        let z:Int32=(directions&4 != 0 ? 100:0)-(directions&1 != 0 ? 100:0)
        model.motion(x,z)
    }
    private func itemName(_ id:UInt32)->String{
        let names=["","Shell","Twig","Fishing rod","Silverfin","Moonstripe","Dawnbell","Watering can","Sunpear","Shovel","Fossil","Net","Cedarwing","Amber lantern moth","Potted sapling","Cedar bench","Stone","Axe","Wood","Coastal lantern","Copperwake"]
        return Int(id)<names.count ? names[Int(id)] : "Island item"
    }
    private var playSurface:some View{
        VStack(spacing:8){
            HStack{
                Text(model.status).font(.headline).foregroundStyle(.white)
                Spacer()
                Picker("Controller",selection:$profile){Text("Switch").tag(UInt32(0));Text("Xbox").tag(UInt32(1))}
                    .pickerStyle(.menu).tint(.white)
                    .onChange(of:profile){_,value in directions=0;model.setProfile(value)}
            }.padding(.top,8)
            HStack{
                Text(model.hud).font(.caption).foregroundStyle(.white)
                Spacer()
                Button("Map"){directions=0;model.openAtlas()}.buttonStyle(.bordered).tint(.white)
                Button("Backup"){directions=0;model.openBackup()}.buttonStyle(.bordered).tint(.white)
            }
            NativeIslandView(model:model).frame(maxWidth:.infinity,maxHeight:.infinity)
            HStack{
                HoldControl(title:"←"){direction(2,$0)}
                HoldControl(title:"↑"){direction(1,$0)}
                HoldControl(title:"↓"){direction(4,$0)}
                HoldControl(title:"→"){direction(8,$0)}
            }
            HStack{
                HoldControl(title:"Interact"){model.press(profile==0 ? 2:1,$0)}
                HoldControl(title:"Run"){model.press(profile==0 ? 1:2,$0)}
                HoldControl(title:"Pick up"){model.press(profile==0 ? 4:8,$0)}
                HoldControl(title:"Pockets"){model.press(profile==0 ? 8:4,$0)}
            }
            HStack{
                HoldControl(title:"Tool ◀"){model.press(16,$0)}
                HoldControl(title:"Tool ▶"){model.press(32,$0)}
                HoldControl(title:"Camera"){model.press(64,$0)}
                HoldControl(title:model.paused ? "Resume":"Pause"){model.press(128,$0)}
                Button("Tool ring"){model.openToolRing()}.buttonStyle(.bordered)
            }
            ScrollView(.horizontal,showsIndicators:false){HStack{
                ForEach([IslandUtility.workbench,.improvements,.landscape,.trade,.market,.seeds,.roof,.care,.fence,.mail,.trail,.catchDay,.appearance,.flourishing,.nature,.milestones]){menu in
                    let label: String = switch menu{
                        case .workbench:"Craft"
                        case .improvements:"Home"
                        case .landscape:"Paths"
                        case .trade:"Trade"
                        case .market:"Market"
                        case .seeds:"Seeds"
                        case .roof:"Roof"
                        case .care:"Care"
                        case .fence:"Fence"
                        case .nature:"Nature"
                        case .mail:"Mail"
                        case .trail:"Trail"
                        case .catchDay:"Catch Day"
                        case .appearance:"Looks"
                        case .flourishing:"Island"
                        default:"Journal"
                    }
                    Button(label){directions=0;model.openUtility(menu)}
                        .buttonStyle(.bordered).accessibilityLabel(menu.rawValue)
                }
            }}.font(.caption)
        }.padding(.horizontal,8).padding(.bottom,8)
        .background(Color(red:0.11,green:0.19,blue:0.18))
    }
    private var gameSheets:some View{
        playSurface
        .sheet(isPresented:$model.showPockets,onDismiss:{model.acceptNeutral()}){
            NavigationStack{
                if let menu=model.pocketMenu{
                    List(menu.choices){choice in
                        Button(choice.label){
                            if choice.eat{model.eatPocket(choice,charges:menu.charges)}
                            else{model.selectPocket(choice.index)}
                        }
                    }.navigationTitle(menu.title)
                }else{Text("Pockets unavailable.").navigationTitle("Pockets")}
            }
        }
        .sheet(isPresented:$model.showToolRing,onDismiss:{model.toolRingMenu=nil;model.acceptNeutral()}){
            NavigationStack{
                if let menu=model.toolRingMenu{
                    List(menu.options){option in
                        Button{
                            model.chooseRingTool(menu,desired:option.id)
                        }label:{
                            HStack{Text(option.name);Spacer();if option.active{Text("Equipped")}else if !option.owned{Text("Locked")}}
                        }.disabled(!option.owned)
                    }.navigationTitle("Tool ring")
                }else{Text("Tool ring unavailable.").navigationTitle("Tool ring")}
            }
        }
        .sheet(item:$model.utility,onDismiss:{pendingChoice=nil;model.neighborMenu=nil;model.chestMenu=nil;model.atlasSnapshot=nil;model.natureGuide=nil;model.rugPoseMenu=nil;model.tablePoseMenu=nil;model.seatPoseMenu=nil;model.marketMenu=nil;model.cultivarMenu=nil;model.roofMenu=nil;model.careMenu=nil;model.fenceMenu=nil;model.natureMenu=nil;model.mailMenu=nil;model.trailMenu=nil;model.catchDayMenu=nil;model.appearanceMenu=nil;model.flourishingMenu=nil;model.acceptNeutral()}){menu in
            NavigationStack{
                if menu == .flourishing,let flourishing=model.flourishingMenu{
                    NativeFlourishingView(menu:flourishing)
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .appearance,let appearance=model.appearanceMenu{
                    NativeAppearanceView(menu:appearance){model.changeAppearance(appearance,desired:$0)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Cancel"){model.utility=nil}}}
                }else if menu == .catchDay,let catchDay=model.catchDayMenu{
                    NativeCatchDayView(menu:catchDay){model.claimCatchDay(catchDay)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .trail,let trail=model.trailMenu{
                    NativeTrailView(menu:trail){model.stampTrail(trail)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .mail,let mail=model.mailMenu{
                    List{
                        Section{Text(String(mail.unread)+" unread · "+String(mail.cards.count)+" / 7 postcards")}
                        if mail.cards.isEmpty{Text("No postcards yet. Check again on a new island day.")}
                        ForEach(mail.cards){card in
                            VStack(alignment:.leading,spacing:8){
                                Text(card.sender).font(.headline)
                                Text(card.date+(card.read ? " · Read" : " · New")).font(.caption)
                                Text(card.text)
                                Button(card.read ? "Read" : "Mark as read"){model.markMailRead(card)}
                                    .disabled(card.read).accessibilityLabel("Read postcard from "+card.sender+", "+card.date)
                            }.padding(.vertical,6)
                        }
                    }.navigationTitle("Island mail")
                    .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .nature,let nature=model.natureMenu{
                    List{
                        Section{Text(nature.summary)}
                        Section("Island weather outlook"){
                            ForEach(nature.outlook){slot in Text(slot.label)}
                        }
                        Section("Upcoming island events"){
                            ForEach(nature.events){event in Text(event.label)}
                        }

                        ForEach(nature.rows){row in
                            VStack(alignment:.leading,spacing:4){
                                Text(row.name).font(.headline)
                                Text(row.state)
                                Text("Found: "+String(row.found)+" · Pockets: "+String(row.held)+" · Chest: "+String(row.stored)).font(.caption)
                                Text((row.active ? "Window open" : "Outside window")+" · "+row.window).font(.caption)
                            }
                        }
                        Section{Text("Windows describe season and time, not a guaranteed catch. Visit the cottage counter to donate a retained specimen.")}
                    }.navigationTitle("Nature journal")
                    .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .fence,let fence=model.fenceMenu{
                    NativeFenceView(menu:fence){design in model.commitFence(fence,design)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .care,let care=model.careMenu{
                    NativeCareView(menu:care){model.commitCare(care)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .roof,let roof=model.roofMenu{
                    NativeRoofView(menu:roof){design in model.commitRoof(roof,design)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .seeds,let seeds=model.cultivarMenu{
                    NativeCultivarView(menu:seeds){design in model.commitCultivar(seeds,design)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .market,let market=model.marketMenu{
                    NativeMarketView(menu:market){count in model.commitMarket(market,count)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .atlas,let atlas=model.atlasSnapshot{
                    NativeAtlasView(atlas:atlas)
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else if menu == .chest,let chest=model.chestMenu{
                    NativeChestView(menu:chest){row,count,deposit in model.commitChest(row,count,deposit)}
                        .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                }else{
                List{
                    if menu == .milestones,let guide=model.natureGuide{
                        NavigationLink("Island field guide"){NativeFieldGuideView(guide:guide)}
                    }
                    if menu == .neighbor,let neighbor=model.neighborMenu{
                        VStack(alignment:.leading,spacing:8){
                            Text(neighbor.line).font(.body)
                            Text("Friendship "+String(neighbor.friendship)+"/100").font(.caption).foregroundStyle(.secondary)
                        }
                    }
                    if menu == .style,let seat=model.seatPoseMenu{
                        NavigationLink("Arrange window seat"){NativeSeatArrangementView(menu:seat){candidate in model.commitSeatArrangement(seat,candidate)}}
                    }
                    if menu == .style,let table=model.tablePoseMenu{
                        NavigationLink("Arrange cedar side table"){NativeTableArrangementView(menu:table){candidate in model.commitTableArrangement(table,candidate)}}
                    }
                    if menu == .style,let rug=model.rugPoseMenu{
                        NavigationLink("Arrange rug position"){NativeRugArrangementView(menu:rug){candidate in model.commitRugArrangement(rug,candidate)}}
                    }
                    ForEach(model.choices){choice in
                        Button{if menu == .improvements || menu == .trade || menu == .neighbor {pendingChoice=choice}else{model.commitUtility(choice.id)}} label:{
                            VStack(alignment:.leading){
                                Text(choice.title)
                                Text(choice.detail).font(.caption).foregroundStyle(.secondary)
                            }
                        }.disabled(!choice.ready)
                    }
                }.navigationTitle(menu == .neighbor ? model.neighborMenu?.name ?? menu.rawValue : menu.rawValue)
                    .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){model.utility=nil}}}
                    .confirmationDialog(pendingChoice?.title ?? "Confirm",isPresented:Binding(get:{pendingChoice != nil},set:{if !$0{pendingChoice=nil}}),presenting:pendingChoice){choice in
                        Button("Confirm"){model.commitUtility(choice.id);pendingChoice=nil}
                        Button("Cancel",role:.cancel){pendingChoice=nil}
                    }message:{choice in Text(choice.detail)}
                }
            }
        }
    }
    private var backupPresentation:some View{
        gameSheets
        .confirmationDialog("Island backup",isPresented:$model.backupMenu){
            Button("Export portable island"){
                if let bytes=model.prepareExport(){backupDocument=NativeBackupDocument(data:bytes);showBackupExporter=true}
            }
            Button("Import portable island"){importToken=model.beginBackupImport();showBackupImporter=true}
            Button("Review previous island"){model.reviewRecovery()}
            Button("Cancel",role:.cancel){}
        }
        .fileExporter(isPresented:$showBackupExporter,document:backupDocument,contentType:.plainText,defaultFilename:"driftwillow-island"){result in
            switch result{
            case .success:model.status="Portable island exported. Press Pause to resume."
            case .failure:model.status="Export canceled or unavailable. Island unchanged."
            }
            backupDocument=nil
        }
        .fileImporter(isPresented:$showBackupImporter,allowedContentTypes:[.data]){result in
            let token=importToken
            switch result{
            case .failure:model.cancelBackup(token)
            case .success(let url):
                Task{
                    let bytes=await Task.detached{
                        let scoped=url.startAccessingSecurityScopedResource()
                        defer{if scoped{url.stopAccessingSecurityScopedResource()}}
                        return NativeBackup.read(url)
                    }.value
                    model.reviewBackup(bytes,token:token)
                }
            }
        }
        .alert("Replace current island?",isPresented:$model.showingImportReview,presenting:model.backupReview){review in
            Button("Replace island",role:.destructive){model.commitBackup(review)}
            Button("Cancel",role:.cancel){model.cancelBackup(review.token)}
        }message:{review in
            Text(review.description+"\n\nYour current island will be kept in the previous-island recovery slot, replacing that slot if it exists.")
        }
    }
    var body:some View{
        backupPresentation
        .onChange(of:phase){_,newPhase in if newPhase != .active{directions=0;model.focusLost()}else{model.acceptNeutral()}}
    }
}
@main
@MainActor
struct DriftwillowApp:App {
    var body:some Scene{WindowGroup{IslandContent()}}
}
