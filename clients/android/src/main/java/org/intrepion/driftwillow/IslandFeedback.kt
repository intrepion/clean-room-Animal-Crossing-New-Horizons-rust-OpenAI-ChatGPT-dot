package org.intrepion.driftwillow

/** Presentation-only original strings for stable native feedback; no game-rule duplication. */
object IslandFeedback {
    fun itemName(id:Int):String=when(id){
        1->"Shell";2->"Twig";3->"Fishing rod";4->"Silverfin";5->"Moonstripe";6->"Dawnbell"
        7->"Watering can";8->"Sunpear";9->"Shovel";10->"Fossil";11->"Net";12->"Cedarwing"
        13->"Amber lantern moth";14->"Potted sapling";15->"Cedar bench";16->"Stone";17->"Axe";18->"Wood";19->"Coastal lantern";20->"Copperwake"
        else->"Unknown island item"
    }
    private fun pick(items:List<String>,code:Int)=items.getOrElse(code){"Nothing changed."}
    fun pickup(code:Int):String=pick(listOf(
        "Nothing within reach.","Picked up a shell.","Your pockets are full.","Picked up a twig.",
        "Picked a dawnbell.","Picked up a sunpear.","Picked up the cedar bench.","Picked up a stone.",
        "Picked up a piece of wood.","Picked up the coastal lantern."
    ),code)
    fun netCatch(code:Int):String=pick(listOf(
        "Hold the net before releasing.","Caught a cedarwing!","The net missed.","Your pockets are full.","Caught an amber lantern moth!"
    ),code)
    fun tool(code:Int):String=pick(listOf("Hands free.","Fishing rod equipped.","Watering can equipped.","Shovel equipped.","Net equipped.","Axe equipped."),code)
    fun context(equipped:Boolean,kind:Int,code:Int):String=if(equipped){
        when(kind){
            1->pick(listOf("Equip a fishing rod first.","Face the water.","Cast the line. Watch for a bite.","Too early.","Caught a silverfin!","Pockets full; fish released.","Caught a moonstripe!","Caught a copperwake!"),code)
            2->if(code>0)"Watered $code garden ${if(code==1)"bed" else "beds"}." else "No thirsty plants in reach."
            3->pick(listOf("The shovel is not ready.","Dug a hole.","Filled the hole.","That ground cannot be dug.","Found a fossil!","Pockets full; fossil remains.","Lifted a sapling.","Cannot carry another sapling.","Cleared an empty flower bed.","A plant is still growing here.","Loosened a stone.","Pick up the loose stone first.","This rock is finished for today.","Lifted the adult sunpear tree.","Enjoy a sunpear snack before moving this tree.","Let the tree rest before moving."),code)
            4->if(code!=0)"Net ready. Release to swing." else "Hold to ready your net."
            5->pick(listOf("The axe is not ready.","Loosened a piece of wood.","Pick up the wood first.","This tree is finished for today.","Face a tree."),code)
            6->pick(listOf("Landscape mode is unavailable.","Laid a path.","Cleared a path.","That tile is blocked.","Replaced the path material."),code)
            else->"Nothing changed."
        }
    }else{
        when(kind){
            2->if(code==1)"Welcome home." else "Cannot enter from here."
            3->if(code==1)"Back outside." else "Cannot leave from here."
            4->pick(listOf("Nothing here to use.","Settled down for a rest.","Back on your feet.","Took a closer look at the cabinet.","Nothing here to use.","Your nature collection.","Your home storage."),code)
            5->pick(listOf("Face a tree.","A twig fell!","A twig is waiting below.","This tree is finished for today.","Stow your tool and try again.","A sunpear fell!","Fruit is waiting below."),code)
            6->pick(listOf("Face a garden bed.","Planted a dawnbell.","Watered the dawnbell.","Already watered.","A dawnbell is blooming.","The garden is not ready."),code)
            7,8->when(code){1->"A friendly hello.";2->"You've already greeted them today.";3->"A familiar friend smiles.";else->"No neighbor within reach."}
            9->if(code==1)"Turned the cedar bench." else "Cannot turn the bench here."
            10->"Back on your feet."
            11->if(code==1)"Switched on the lantern." else if(code==2)"Switched off the lantern." else "The lantern is out of reach."
            12->if(code==1)"Filled the hole." else "No hole in reach."
            else->"Look around and try another action."
        }
    }
    fun recipe(code:Int):String=when(code){
        1->"Ready to craft";2->"Already owned";3->"Missing ingredients";4->"Face the cottage workbench";5->"Pockets full";else->"Recipe unavailable"
    }
    fun improvementName(id:Int):String=pick(listOf("Cedar bench","Cottage expansion","Decor palettes","Landscape permit","Wardrobe","Pocket expansion","Invite Mira","Woven rug","Cedar side table","Window seat","Cedar fence kit","Northlight pier","Home chest expansion"),id)
    fun improvementPrice(id:Int,cost:Int):String=when(id){
        in 0..3,7,8,9,10,11->"$cost coins";4,5,12->"$cost island stamps";6->"Free";else->"Unavailable"
    }
    fun improvement(id:Int,code:Int):String=when(code){
        1->"Ready";2->"Face the cottage counter";3->"Already owned"
        4->if(id==6)"No suitable site" else if(id in 4..5||id==12)"Need more island stamps" else "Need more coins"
        5->if(id==6||id==12)"Expand your cottage first" else "Pockets full"
        else->"Unavailable"
    }
    fun saleName(kind:Int):String=when(kind){
        0->"Shells";1->"Silverfin";2->"Moonstripe";3->"Dawnbells";4->"Sunpears";5->"Fossils";6->"Cedarwings";7->"Amber lantern moths";8->"Stones";9->"Wood";10->"Copperwake";else->"Unknown find"
    }
    fun saleResult(code:Int):String=when(code){
        1->"Sale complete.";2->"Face the cottage counter.";3->"No retained finds of this kind.";4->"Island ledger could not confirm these finds.";5->"Sale unavailable.";6->"Your quote changed. Review again.";else->"Sale unavailable."
    }
    fun donationResult(code:Int):String=when(code){
        1->"Ready to donate";2->"Face the cottage counter";3->"No retained specimen";4->"Already exhibited";5->"Island ledger unavailable";else->"Donation unavailable"
    }
    fun neighborName(id:Int):String=when(id){1->"Alder Finch";2->"Mira Sedge";else->"Neighbor"}
    fun giftStatus(code:Int):String=when(code){
        1->"Ready to offer";2->"Already gifted today";3->"No retained item";4->"Greet your neighbor first";5->"Friendship is full";else->"Unavailable"
    }
    fun errandLabel(status:Int,kind:Int,reward:Int):String{
        val name=when(kind){1->"shell";2->"twig";3->"stone";4->"wood";else->"item"}
        return when(status){1->"Accept a $name errand • $reward coins";2->"Deliver one $name • $reward coins";3->"Today's errand is complete";else->"No errand offered"}
    }
    fun styleName(kind:Int,value:Int):String=when(kind){
        0->if(value==0)"By the walls" else "Framed window"
        1->pick(listOf("Locked","Original","Sea glass","Evening ochre"),value)
        2->pick(listOf("Locked","Original","Kelp green","Berry","Twilight"),value)
        3->pick(listOf("Locked","Tidegrass","Sunset","Storm"),value)
        else->"Unavailable"
    }
    fun rugResult(code:Int):String=when(code){
        0->"Enter the cottage with an owned rug.";2->"Invalid rug pattern.";3->"Rug changed. Review again.";else->"Rug unavailable."
    }
    fun styleResult(code:Int):String=when(code){
        0->"Not available in the cottage.";2->"Invalid style.";3->"Step clear of the new furniture first.";4->"Style changed. Review again.";else->"Style unavailable."
    }
    fun storageResult(code:Int):String=when(code){
        1->"Transfer complete.";2->"Face the home chest.";3->"Invalid transfer.";4->"Not enough items.";5->"The chest is full.";6->"Your pockets are full.";7->"Storage contents changed. Review again.";else->"Storage unavailable."
    }
    fun milestoneName(id:Int):String=when(id){
        0->"Shore Walker";1->"Patient Angler";2->"Garden Keeper";3->"Orchard Planter";4->"Collection Maker";5->"Room to Grow";6->"Good Neighbor";7->"Stone Gatherer";8->"Timber Tender";9->"Helping Hand";10->"Daily Care";11->"Tideglass Seasons";12->"Northlight Catch";13->"Pier Builder";14->"Fish Variety";else->"Unknown milestone"
    }
    fun milestoneStatus(state:Int,id:Int):String=when{
        id !in 0..14->"Unavailable"
        state and (1 shl (16+id))!=0->"Claimed"
        state and (1 shl id)!=0->"Claim stamp"
        else->"In progress"
    }
    fun landscapeMaterial(id:Int):String=when(id){1->"Packed earth";2->"Flagstone";3->"Boardwalk";else->"Unknown material"}
    fun pocket(item:Int,code:Int):String=when(item){
        3,7,9,11,17->when(code){1->"${itemName(item)} equipped.";2->"${itemName(item)} stowed.";else->"That tool is unavailable."}
        15,19->if(code==1)"Placed the ${itemName(item).lowercase()}." else "Cannot place that item here."
        20->when(code){1->"Released the copperwake.";2->"Face water at the shore to release.";3->"No retained copperwake.";else->"That pocket selection is unavailable."}
        6,8,14->if(code==1)"Planted the ${itemName(item).lowercase()}." else "Cannot plant that item here."
        else->"That pocket selection is unavailable."
    }
}

data class TradeOption(val id:Int,val donation:Boolean,val quote:Int,val result:Int)
data class MilestoneOption(val id:Int,val goal:Int,val progress:Int,val status:String,val ready:Boolean)
data class NeighborOption(val item:Int,val ready:Boolean,val label:String,val errand:Boolean=false)
data class NeighborMenu(val who:Int,val day:Int,val line:String,val friendship:Int,val errand:Int,val kind:Int,val reward:Int,val options:List<NeighborOption>)
data class ChestRow(val kind:Int,val held:Int,val stored:Int,val expected:Long,val depositMax:Int,val withdrawMax:Int)
data class ChestMenu(val total:Int,val capacity:Int,val rows:List<ChestRow>)
data class HomeStyleOption(val kind:Int,val expected:Int,val ready:Boolean,val label:String)
object IslandMenus {
    fun style(session:IslandSession):List<HomeStyleOption>?{
        val f=IntArray(IslandStyle.SIZE)
        if(!session.fillStyleReview(f)||f[IslandStyle.INDOORS]==0)return null
        val layout=f[IslandStyle.LAYOUT];val decor=f[IslandStyle.DECOR];val outfit=f[IslandStyle.OUTFIT]
        val move=f[IslandStyle.NEXT_LAYOUT]==1
        val rug=session.rugStyle()?:0
        return listOf(
            HomeStyleOption(0,layout,move,"Furniture: "+IslandFeedback.styleName(0,layout)+(if(move)"" else " — Step clear first")),
            HomeStyleOption(1,decor,decor!=0,"Wallpaper: "+IslandFeedback.styleName(1,decor)),
            HomeStyleOption(2,outfit,outfit!=0,"Outfit: "+IslandFeedback.styleName(2,outfit)),
            HomeStyleOption(3,rug,rug!=0,"Woven rug: "+IslandFeedback.styleName(3,rug)),
            HomeStyleOption(4,rug,rug!=0,"Arrange rug position"),
            HomeStyleOption(5,0,TablePoseMenu.from(session)!=null,"Arrange cedar side table"),
            HomeStyleOption(6,0,SeatPoseMenu.from(session)!=null,"Arrange window seat")
        )
    }
    fun chest(session:IslandSession):ChestMenu?{
        val f=IntArray(51)
        if(!session.fillStorageReviewV4(f)||f[IslandStorageV2.AT_CHEST]==0||f[26] !in listOf(100,200)||f[1] !in 0..f[26])return null
        val kinds=IslandStorageV2.kinds
        val rows=kinds.indices.map{i->
            val held=f[IslandStorageV2.HELD+i];val stored=f[IslandStorageV2.STORED+i];val deposit=f[27+i];val withdraw=f[39+i]
            if(deposit !in 0..minOf(held,f[26]-f[1])||withdraw !in 0..stored)return null
            ChestRow(kinds[i],held,stored,IslandStorageV2.expectation(f,i)!!,deposit,withdraw)
        }
        return ChestMenu(f[IslandStorageV2.TOTAL],f[26],rows)
    }
    fun neighbor(session:IslandSession):NeighborMenu?{
        val fields=IntArray(IslandResident.SIZE)
        if(!session.fillResidentReview(fields)||fields[IslandResident.RESIDENT]==0)return null
        val gifts=listOf(1 to IslandResident.SHELL,6 to IslandResident.FLOWER,8 to IslandResident.FRUIT).map{(item,index)->
            val result=fields[index]
            NeighborOption(item,result==1,"Offer "+IslandFeedback.itemName(item)+" — "+IslandFeedback.giftStatus(result))
        }
        val errand=fields[IslandResident.ERRAND]
        val kind=fields[IslandResident.ERRAND_KIND]
        val reward=fields[IslandResident.REWARD]
        val who=fields[IslandResident.RESIDENT]
        val options=if(who==2)gifts+NeighborOption(0,errand==1||errand==2,IslandFeedback.errandLabel(errand,kind,reward),true) else gifts
        val line=session.dialogueText(who,session.conversationCode()?:return null)?:return null
        return NeighborMenu(who,fields[IslandResident.DAY],line,fields[IslandResident.FRIENDSHIP],errand,kind,reward,options)
    }
    fun trade(session:IslandSession):List<TradeOption>? {
        val counter=session.donationPreview(4)?:return null
        if(counter==2)return null
        val sales=(0..10).map{kind->val quote=session.saleQuote(kind)?:0;TradeOption(kind,false,quote,if(quote>0)1 else 3)}
        val donations=listOf(4,5,10,12,13,20).map{item->TradeOption(item,true,0,session.donationPreview(item)?:0)}
        return sales+donations
    }
    fun milestones(session:IslandSession):List<MilestoneOption>? {
        val state=session.milestoneState()?:return null
        return (0..14).map{id->
            val encoded=session.milestoneProgress(id)?:0
            MilestoneOption(id,encoded ushr 16,encoded and 65535,IslandFeedback.milestoneStatus(state,id),(state and (1 shl id))!=0 && (state and (1 shl (16+id)))==0)
        }
    }
}


/** Bounded document bytes; no provider path, file permission, or stream is retained. */
object PortableBackup {
    const val MAX_BYTES=8192
    const val MAX_DOCUMENT_BYTES=MAX_BYTES+2
    /** Canonical ASCII hex payload; allow exactly one trailing LF or CRLF in a document. */
    fun normalize(input:ByteArray):ByteArray?{
        if(input.isEmpty()||input.size>MAX_DOCUMENT_BYTES)return null
        var end=input.size
        if(input[end-1]==10.toByte()){
            end--
            if(end>0&&input[end-1]==13.toByte())end--
        }
        if(end !in 2..MAX_BYTES||end%2!=0)return null
        val output=ByteArray(end)
        for(i in 0 until end){
            val c=input[i].toInt() and 255
            output[i]=when(c){
                in 48..57,in 97..102->c.toByte()
                in 65..70->(c+32).toByte()
                else->return null
            }
        }
        return output
    }
    fun read(input:java.io.InputStream):ByteArray?{
        val bounded=ByteArray(MAX_DOCUMENT_BYTES+1)
        var used=0
        while(used<bounded.size){
            val n=input.read(bounded,used,bounded.size-used)
            if(n<0)break
            if(n==0)return null
            used+=n
        }
        return if(used in 1..MAX_DOCUMENT_BYTES)normalize(bounded.copyOf(used)) else null
    }
    fun description(review:LongArray):String{
        if(review.size<IslandBackup.SIZE||review[IslandBackup.VALID]!=1L)return "Invalid island backup"
        val day=review[IslandBackup.DAY].toString()
        return "Island day "+day+" • "+review[IslandBackup.COINS]+" coins • "+review[IslandBackup.POCKETS]+"/"+review[IslandBackup.CAPACITY]+" pockets"
    }
}
data class ImportReview(val proposal:ByteArray,val baseline:ByteArray,val details:LongArray)


data class AtlasPlace(val name:String,val index:Int?,val detail:String)
data class AtlasSnapshot(val x:Int,val z:Int,val indoors:Boolean,val day:Int,val tiles:IntArray,val bench:Int,val lantern:Int){
    val paths:Int get()=tiles.count{(it ushr 7)and 3!=0}
    val plantedTrees:Int get()=tiles.count{(it ushr 9)and 7!=0}
    val playerTile:Int get()=(z/1000).coerceIn(0,31)*32+(x/1000).coerceIn(0,31)
}
object AtlasPresentation{
    fun review(session:IslandSession):AtlasSnapshot?{
        val fields=IntArray(IslandAtlas.SIZE)
        if(!session.fillAtlasReview(fields))return null
        return AtlasSnapshot(fields[0],fields[1],fields[2]!=0,fields[3],fields.copyOfRange(6,1030),fields[4],fields[5])
    }
    fun sector(index:Int):String{
        val i=index.coerceIn(0,1023)
        return ('A'+(i%32)/8).toString()+((i/32)/8+1)
    }
    fun describe(index:Int,word:Int):String{
        val path=(word ushr 7)and 3
        val orchard=(word ushr 9)and 7
        val resident=(word ushr 12)and 3
        val feature=(word ushr 3)and 15
        val label=when{
            path==1->"Packed-earth path";path==2->"Flagstone path";path==3->"Boardwalk"
            orchard==4->"Planted sunpear tree";orchard!=0->"Young sunpear tree"
            feature==6&&resident==2->"Mira Sedge";feature==6->"Alder Finch"
            feature==9->"Cedar bench facing "+listOf("north","east","south","west")[(word ushr 14)and 3]
            feature==10->"Coastal lantern • "+if((word ushr 16)and 1==1)"lit" else "unlit"
            feature!=0->listOf("","Coastal tree","Weathered stone","Shell","Your cottage","Fallen twig","Neighbor","Dawnbell garden","Young sunpear tree").getOrElse(feature){"Island feature"}
            else->listOf("Open sea","Sandy shore","Grass","Northlight pier").getOrElse(word and 7){"Unknown terrain"}
        }
        return sector(index)+" • "+label
    }
    fun color(word:Int):Int{
        val path=(word ushr 7)and 3
        val feature=(word ushr 3)and 15
        val orchard=(word ushr 9)and 7
        return when{
            path==1->0xffbf996d.toInt();path==2->0xff9aada7.toInt();path==3->0xffb98b61.toInt()
            feature==4->0xff845442.toInt();feature==7->0xff96704e.toInt();feature==10->0xffe4b05e.toInt();feature==9->0xffb98b61.toInt()
            feature==6->if((word ushr 12)and 3==2)0xff9879a3.toInt() else 0xff597f83.toInt()
            orchard==4||feature==1->0xff355d4a.toInt();orchard>0->0xffa8cb83.toInt()
            feature==2->0xffa7aaa2.toInt();feature==3->0xfffff1c7.toInt()
            else->when(word and 7){1->0xffefd39a.toInt();2->0xff7fad6c.toInt();3->0xffa8734a.toInt();else->0xff9bcace.toInt()}
        }
    }
    fun landmarks(snapshot:AtlasSnapshot):List<AtlasPlace>{
        val places=mutableListOf<AtlasPlace>()
        snapshot.tiles.forEachIndexed{index,word->
            when((word ushr 3)and 15){
                4->places.add(AtlasPlace("Your cottage",index,"Workbench and home"))
                6->places.add(AtlasPlace(if((word ushr 12)and 3==2)"Mira Sedge" else "Alder Finch",index,"Resident"))
                9->places.add(AtlasPlace("Cedar bench",index,describe(index,word)))
                10->places.add(AtlasPlace("Coastal lantern",index,describe(index,word)))
            }
        }
        if(snapshot.bench==1)places.add(AtlasPlace("Cedar bench",null,"In pockets"))
        if(snapshot.lantern==1)places.add(AtlasPlace("Coastal lantern",null,"In pockets"))
        return places.sortedBy{it.name}
    }
}

data class FieldGuideEntry(val kind:Int,val lifetime:Long,val held:Long,val stored:Long,val donated:Boolean){
    val name:String get()=when(kind){4->"Silverfin";5->"Moonstripe";10->"Coastal fossil";12->"Cedarwing";13->"Amber lantern moth";else->"Unknown specimen"}
    val habitat:String get()=when(kind){
        4->"Fish from sandy shores during dawn and day."
        5->"Fish from sandy shores at dusk and night."
        10->"Dig marked ground with a shovel."
        12->"Coastal trees, year-round. Approach without running."
        13->"Coastal trees from April through October. Approach without running."
        else->"Unavailable"
    }
    val progress:String get()=if(donated)"Exhibited" else if(lifetime>0)"Discovered" else "Not discovered"
}
data class FieldGuideSnapshot(val day:Long,val discovered:Int,val exhibited:Int,val entries:List<FieldGuideEntry>)
object FieldGuidePresentation{
    fun review(session:IslandSession):FieldGuideSnapshot?{
        val words=IntArray(28)
        if(!session.fillNatureReview(words))return null
        val entries=(0..4).map{i->
            val offset=3+i*5
            FieldGuideEntry(words[offset],words[offset+1].toUInt().toLong(),words[offset+2].toUInt().toLong(),words[offset+3].toUInt().toLong(),words[offset+4]!=0)
        }
        return FieldGuideSnapshot(words[0].toUInt().toLong(),words[1],words[2],entries)
    }
}

data class RugPoseMenu(val width:Int,val depth:Int,val expected:Int,val visible:Int){
    companion object{
        fun from(session:IslandSession):RugPoseMenu?{
            val f=IntArray(7)
            return if(session.fillRugPose(f)&&f[0]==1&&f[1]>0&&f[2]==1&&f[3] in 6..8&&f[4] in 5..7)RugPoseMenu(f[3],f[4],f[5],f[6]) else null
        }
    }
    private fun position(code:Int):Triple<Int,Int,Boolean>?{
        if(code==1)return null
        if(code==0)return Triple((width-4)/2,1,false)
        if(code !in 2..129)return null
        val n=code-2
        return Triple(n%8,n/8%8,n>=64)
    }
    fun moved(code:Int,dx:Int,dz:Int,rotate:Boolean=false):Int{
        val (x,z,oldTurn)=position(code)?:Triple((width-4)/2,1,false)
        val turn=oldTurn xor rotate
        val w=if(turn)3 else 4;val d=if(turn)4 else 3
        return 2+(x+dx).coerceIn(0,width-w)+8*(z+dz).coerceIn(0,depth-1-d)+if(turn)64 else 0
    }
    fun detail(code:Int):String{
        val (x,z,turn)=position(code)?:return "Rug stowed"
        return "Column "+(x+1)+", row "+(z+1)+" • "+if(turn)"3 × 4 • Rotated" else "4 × 3 • Straight"
    }
    fun grid(code:Int):String{
        val pos=position(code)
        return (0 until depth).joinToString("\n"){z->
            (0 until width).joinToString(" "){x->
                if(z==depth-1)"D" else if(pos!=null&&x in pos.first until pos.first+(if(pos.third)3 else 4)&&z in pos.second until pos.second+(if(pos.third)4 else 3))"R" else "·"
            }
        }
    }
}

data class TablePoseMenu(val width:Int,val depth:Int,val expected:Int,val low:Int,val high:Int,val canStow:Boolean){
    companion object{
        fun from(session:IslandSession):TablePoseMenu?{
            val f=IntArray(7)
            return if(session.fillTableReview(f)&&f[0]==1&&f[1]==1&&f[4]>0&&f[2] in 6..8&&f[3] in 5..7)TablePoseMenu(f[2],f[3],f[4],f[5],f[6],session.previewTable(f[4],1)==1) else null
        }
    }
    fun ready(code:Int):Boolean{
        if(code==1)return canStow
        if(code !in 2..65)return false
        val i=code-2
        return if(i<32)(low ushr i)and 1==1 else (high ushr (i-32))and 1==1
    }
    fun label(code:Int):String=if(code==1){if(canStow)"Side table stowed" else "Move or stow the window seat first."} else "Column "+((code-2)%8+1)+", row "+((code-2)/8+1)
}

data class SeatPoseMenu(val width:Int,val depth:Int,val expected:Int,val horizontalLow:Int,val horizontalHigh:Int,val verticalLow:Int,val verticalHigh:Int,val canStow:Boolean){
    companion object{
        fun from(session:IslandSession):SeatPoseMenu?{
            val f=IntArray(9)
            return if(session.fillSeatReview(f)&&f[0]==1&&f[1]==1&&f[4] in 1..129&&f[2] in 6..8&&f[3] in 5..7)SeatPoseMenu(f[2],f[3],f[4],f[5],f[6],f[7],f[8],session.previewSeat(f[4],1)==1) else null
        }
    }
    fun ready(code:Int):Boolean{
        if(code==1)return canStow
        if(code !in 2..129)return false
        val n=code-2;val i=n%64;val turned=n>=64
        val word=if(turned){if(i<32)verticalLow else verticalHigh}else{if(i<32)horizontalLow else horizontalHigh}
        return (word ushr (i%32))and 1==1
    }
    fun label(code:Int):String=if(code==1){if(canStow)"Window seat stowed" else "Move or stow the side table first."} else "Column "+((code-2)%8+1)+", row "+(((code-2)/8)%8+1)+(if(code>=66)" · vertical" else " · horizontal")
}

data class MarketMenu(val open:Boolean,val slot:Int,val side:Int,val price:Int,val held:Int,val limit:Int,val balance:Long,val spoiled:Long){
    companion object{
        fun from(session:IslandSession):MarketMenu?{
            val f=LongArray(9)
            if(!session.fillMarketReview(f)||f[0]!=1L||f[1] !in 0L..1L||f[2] !in 0L..Int.MAX_VALUE.toLong()||f[3] !in 0L..2L||f[4] !in 0L..220L||f[5] !in 0L..20L||f[6] !in 0L..20L||f[7]<0||f[8]<0)return null
            return MarketMenu(f[1]==1L,f[2].toInt(),f[3].toInt(),f[4].toInt(),f[5].toInt(),f[6].toInt(),f[7],f[8])
        }
    }
    fun detail():String=if(!open)"Market closed or face the cottage counter." else (if(side==1)"Buy" else "Sell")+" · $price island coins per basket · up to $limit"
    fun total(count:Int):String=(if(side==1)"Total cost: " else "Total proceeds: ")+(count.toLong()*price)+" island coins"
}

data class CultivarMenu(val mask:Int,val x:Int,val z:Int){
    companion object{
        val names=listOf("Coral","Cream","Violet","Seaglass")
        fun from(session:IslandSession):CultivarMenu?{
            val f=IntArray(5)
            return if(session.fillCultivarReview(f)&&f[0]==1&&f[1]==1&&f[2] in 3..15&&f[3] in 0..31&&f[4] in 0..31)CultivarMenu(f[2],f[3],f[4]) else null
        }
    }
    fun ready(design:Int):Boolean=design in 0..3&&((mask ushr design)and 1)==1
}

data class RoofMenu(val expected:Int){
    companion object{
        val names=listOf("Clay","Seaglass","Juniper","Dusk plum")
        fun from(session:IslandSession):RoofMenu?{
            val f=IntArray(3)
            return if(session.fillRoofReview(f)&&f[0]==1&&f[1]==1&&f[2] in 0..3)RoofMenu(f[2]) else null
        }
    }
    fun canApply(design:Int)=design in 0..3&&design!=expected
}

data class CareMenu(val day:Int,val kind:Int,val shells:Int,val greeted:Int,val activity:Int,val claimed:Boolean,val rewards:Int){
    companion object{
        private val names=listOf("","Gather a tree branch","Catch a fish","Gather a stone","Gather a piece of wood","Catch an insect")
        fun from(session:IslandSession):CareMenu?{
            val f=IntArray(8)
            return if(session.fillCareReview(f)&&f[0]==1&&f[1]>=0&&f[2] in 0..5&&f[3] in 0..2&&f[4] in 0..1&&f[5] in 0..1&&f[6] in 0..1&&f[7]>=0)CareMenu(f[1],f[2],f[3],f[4],f[5],f[6]==1,f[7]) else null
        }
    }
    fun ready()=kind!=0&&shells==2&&greeted==1&&activity==1&&!claimed
    fun detail()=if(kind==0)"Next goals arrive at 5 AM." else "Island day $day • resets at 5 AM\nCollect two shells: $shells / 2\nGreet Alder Finch: $greeted / 1\n${names[kind]}: $activity / 1\nDaily rewards earned: $rewards"+if(claimed)"\nToday's reward claimed." else ""
}

data class FenceMenu(val target:Int,val expected:Int,val stock:Int,val review:List<Int>){
    companion object{
        val names=listOf("Lift fence","East–west fence","North–south fence")
        private val feedback=listOf("No change","Ready to place or rotate","Ready to lift","Tile blocked","No free segments","Target changed","Would disconnect reachable land","Invalid direction")
        fun from(session:IslandSession):FenceMenu?{
            val f=IntArray(7)
            return if(session.fillFenceReview(f)&&f[0]==1&&f[1] in 1..1024&&f[2] in 0..2&&f[3] in 0..8&&f.slice(4..6).all{it in 0..7})FenceMenu(f[1],f[2],f[3],f.slice(4..6)) else null
        }
    }
    fun canApply(design:Int)=design in 0..2&&review.getOrNull(design) in 1..2
    fun detail(design:Int)=feedback.getOrElse(review.getOrElse(design){7}){"Invalid direction"}
}

/** A read-only nature journal; lifetime discovery is distinct from retained or donated specimens. */
data class NatureRow(val item:Int,val found:Long,val held:Int,val stored:Int,val exhibited:Boolean,val window:String,val active:Boolean){
    fun label()=IslandFeedback.itemName(item)+" — "+(if(exhibited)"Displayed" else if(found>0)"Discovered" else "Not yet discovered")+"\nFound: $found · Pockets: $held · Chest: $stored\n"+(if(active)"Window open" else "Outside window")+" · "+window
}
data class WeatherSlot(val day:Int,val minute:Int,val condition:Int){
    fun label():String{
        val date=day.toString().padStart(8,'0').let{it.substring(0,4)+"-"+it.substring(4,6)+"-"+it.substring(6)}
        return date+" "+(minute/60).toString().padStart(2,'0')+":00 · "+listOf("Clear","Cloudy","Rain","Snow")[condition]
    }
    companion object{
        fun from(session:IslandSession):List<WeatherSlot>?{
            val f=IntArray(6)
            if(!session.fillWeatherOutlook(f))return null
            val result=ArrayList<WeatherSlot>(2)
            for(i in 0..1){
                val day=f[i*3];val minute=f[i*3+1];val condition=f[i*3+2]
                if(day == -1 && minute == -1 && condition == -1)continue
                if(day !in 10101..99991231||minute !in 0..1260||minute%180!=0||condition !in 0..3)return null
                result.add(WeatherSlot(day,minute,condition))
            }
            return result
        }
    }
}
data class IslandEventSlot(val index:Int,val day:Int,val opens:Int,val closes:Int,val active:Boolean,val unlocked:Boolean){
    fun label():String{
        val date=day.toString().padStart(8,'0').let{it.substring(0,4)+"-"+it.substring(4,6)+"-"+it.substring(6)}
        val names=listOf("Tideglass Trail","Northlight Catch Day")
        fun time(value:Int)=(value/60).toString().padStart(2,'0')+":"+(value%60).toString().padStart(2,'0')
        val state=if(active)" · Open now" else if(!unlocked)" · Build Northlight pier first" else ""
        return names[index]+" · "+date+" "+time(opens)+"–"+time(closes)+state
    }
    companion object{
        fun from(session:IslandSession):List<IslandEventSlot>?{
            val words=IntArray(10)
            if(!session.fillIslandEvents(words))return null
            val result=ArrayList<IslandEventSlot>(2)
            for(index in 0..1){
                val i=index*5;val day=words[i];val opens=words[i+1];val closes=words[i+2];val active=words[i+3];val unlocked=words[i+4]
                if((i until i+5).all{words[it]==-1})continue
                if(day !in 10101..99991231||opens !in 0..1439||closes !in 1..1440||opens>=closes||active !in 0..1||unlocked !in 0..1)return null
                result.add(IslandEventSlot(index,day,opens,closes,active==1,unlocked==1))
            }
            return result
        }
    }
}
data class NatureMenu(val rows:List<NatureRow>,val outlook:List<WeatherSlot>,val events:List<IslandEventSlot>){
    fun detail()=""+rows.count{it.exhibited}+" / "+rows.size+" exhibits · "+rows.count{it.found>0}+" discovered\n\nIsland weather outlook\n"+outlook.joinToString("\n"){it.label()}+"\n\nUpcoming island events\n"+events.joinToString("\n"){it.label()}+"\n\n"+rows.joinToString("\n\n"){it.label()}+"\n\nWindows describe time and season, not a guaranteed catch. Visit the cottage counter to donate a retained specimen."
    companion object{
        fun from(session:IslandSession):NatureMenu?{
            val mask=session.wildlifeMask()?:return null
            val f=IntArray(20)
            if(!session.fillCollectionReview(f)||f[0]!=1||f[1] and 63!=f[1])return null
            val ids=intArrayOf(4,5,10,12,13,20)
            return NatureMenu(ids.indices.map{i->NatureRow(ids[i],Integer.toUnsignedLong(f[2+i]),f[8+i],f[14+i],f[1] and (1 shl i)!=0,session.wildlifeText(i,1)?:return null,mask and (1 shl i)!=0)},WeatherSlot.from(session)?:return null,IslandEventSlot.from(session)?:return null)
        }
    }
}

data class MailCard(val day:Int,val kind:Int,val read:Boolean,val text:String){
    val date:String get()=day.toString().padStart(8,'0').let{it.substring(0,4)+"-"+it.substring(4,6)+"-"+it.substring(6)}
    val sender:String get()=if(kind<7)"Alder Finch" else "Mira Sedge"
}
data class MailMenu(val available:Boolean,val unread:Int,val cards:List<MailCard>){
    companion object{
        fun from(session:IslandSession):MailMenu?{
            val f=IntArray(18)
            if(!session.fillMailReview(f)||f[0]!=1||f[1] !in 0..1||f[3] !in 0..7||f[2] !in 0..f[3])return null
            val cards=ArrayList<MailCard>(f[3])
            for(i in 0 until f[3]){
                val day=f[4+i*2];val code=f[5+i*2];val kind=code and 127
                if(day !in 10101..99991231||kind !in 1..12||code !in 1..140)return null
                val text=session.mailText(kind)?:return null
                cards.add(MailCard(day,kind,code and 128!=0,text))
            }
            if(cards.count{!it.read}!=f[2])return null
            return MailMenu(f[1]==1,f[2],cards)
        }
    }
}

data class TrailShore(val code:Int,val name:String,val x:Int,val z:Int,val stamped:Boolean,val standing:Boolean)
data class TrailMenu(val day:Int,val station:Int,val visits:Int,val badges:Int,val completed:Int,val shores:List<TrailShore>){
    fun canStamp()=day!=0&&station in 1..4&&visits and (1 shl (station-1))==0
    fun detail():String{
        val state=if(day==0)"Closed until Saturday." else if(visits==15)"Trail complete!" else if(station>0)"Standing at "+shores[station-1].name+"." else "Walk to a shore inlay."
        val keepsakes=listOf("Winter","Spring","Summer","Autumn").mapIndexed{i,name->name+": "+if(badges and (1 shl i)!=0)"Collected" else "Not yet earned"}
        return "Saturdays 05:00-22:00 · Four shores · No coins or pocket space needed.\n"+state+"\n\n"+shores.joinToString("\n"){it.name+" · Column "+(it.x+1)+", row "+(it.z+1)+" · "+if(it.stamped)"Stamped" else "Not stamped"}+"\n\nSeasonal keepsakes\n"+keepsakes.joinToString("\n")+"\n"+completed+" completed trails"
    }
    companion object{
        fun from(session:IslandSession):TrailMenu?{
            val f=IntArray(5)
            if(!session.fillTrailReview(f)||f[0]<0||f[1] !in 0..4||f[2] !in 0..15||f[3] !in 0..15||f[4]<0)return null
            val shores=ArrayList<TrailShore>(4)
            for(code in 1..4){
                val tile=session.trailTile(code)-1
                if(tile !in 0..1023)return null
                val name=session.trailText(code)?:return null
                shores.add(TrailShore(code,name,tile%32,tile/32,f[2] and (1 shl (code-1))!=0,f[1]==code))
            }
            return TrailMenu(f[0],f[1],f[2],f[3],f[4],shores)
        }
    }
}

data class AppearanceOption(val name:String,val color:Int?)
data class AppearanceMenu(val code:Int,val available:Boolean,val groups:List<List<AppearanceOption>>){
    fun selected(group:Int):Int=(code shr listOf(0,3,6,8)[group]) and listOf(7,7,3,3)[group]
    fun desired(indices:List<Int>):Int?{
        if(indices.size!=4||indices.indices.any{indices[it] !in groups[it].indices})return null
        return indices[0] or (indices[1] shl 3) or (indices[2] shl 6) or (indices[3] shl 8)
    }
    companion object{
        fun from(session:IslandSession):AppearanceMenu?{
            val f=IntArray(2)
            if(!session.fillAppearanceReview(f)||f[0] !in 0..1023||f[1] !in 0..1)return null
            val groups=ArrayList<List<AppearanceOption>>(4)
            for((group,count) in listOf(5,5,3,4).withIndex()){
                val options=ArrayList<AppearanceOption>(count)
                for(index in 0 until count){
                    val name=session.appearanceText(group,index)?:return null
                    val color=if(group<3)session.appearancePalette(index shl listOf(0,3,6)[group],group)?:return null else null
                    options.add(AppearanceOption(name,color))
                }
                groups.add(options)
            }
            val menu=AppearanceMenu(f[0],f[1]==1,groups)
            if(menu.desired((0..3).map{menu.selected(it)})!=f[0])return null
            return menu
        }
    }
}

data class FlourishingMeasure(val title:String,val score:Int,val suggestion:String)
data class FlourishingMenu(val rating:Int,val total:Int,val measures:List<FlourishingMeasure>){
    fun detail()="$rating / 5 stars · $total / 100 points"
    companion object{
        fun from(session:IslandSession):FlourishingMenu?{
            val f=IntArray(8)
            if(!session.fillIslandReview(f)||f[0]!=1||f[2] !in 0..100||f[1]!=minOf(5,f[2]/20+1))return null
            val scores=f.copyOfRange(3,8)
            if(scores.any{it !in 0..20}||scores.sum()!=f[2])return null
            val measures=ArrayList<FlourishingMeasure>(5)
            for(i in scores.indices){
                val title=session.islandReviewText(i,0)?:return null
                val suggestion=session.islandReviewText(i,1)?:return null
                measures.add(FlourishingMeasure(title,scores[i],if(scores[i]==20)"Flourishing!" else suggestion))
            }
            return FlourishingMenu(f[1],f[2],measures)
        }
    }
}

data class CatchDayMenu(val day:Int,val onPier:Boolean,val caught:Int,val claimed:Boolean,val pennants:Int,val completed:Int){
    fun canClaim()=day!=0&&onPier&&caught==3&&!claimed
    fun detail():String{
        val state=if(day==0)"Closed. Third Sunday monthly, 8 AM–5 PM." else if(claimed)"Reward claimed." else if(!onPier)"Walk onto Northlight pier." else "Catch Day is open at the pier!"
        val labels=listOf("Winter","Spring","Summer","Autumn").mapIndexed{i,name->name+" pennant: "+if(pennants and (1 shl i)!=0)"Collected" else "Not yet earned"}
        return state+"\nLand three fish on the pier. Keep your fish and earn 120 island coins.\n"+caught+" / 3 fish landed\n\n"+labels.joinToString("\n")+"\n"+completed+" completed catch days"
    }
    companion object{
        fun from(session:IslandSession):CatchDayMenu?{
            val f=IntArray(6)
            if(!session.fillCatchDayReview(f)||f[0]<0||f[1] !in 0..1||f[2] !in 0..3||f[3] !in 0..1||f[4] !in 0..15||f[5]<0)return null
            return CatchDayMenu(f[0],f[1]==1,f[2],f[3]==1,f[4],f[5])
        }
    }
}

data class SnackPocketChoice(val index:Int,val expected:Int,val eat:Boolean,val label:String)
data class SnackPocketMenu(val charges:Int,val choices:List<SnackPocketChoice>){
    val title get()="Pockets · Landscaping $charges/3"
    companion object{
        fun from(words:IntArray):SnackPocketMenu?{
            if(words.size<34||words[0]!=1||words[1] !in 0..3||words[2]<0||words[3] !in 0..4)return null
            val choices=ArrayList<SnackPocketChoice>(31)
            var fruit=0
            for(index in 0 until 30){
                val word=words[index+4];if(word==0)continue
                val kind=word and 65535;val count=word ushr 16
                if(kind !in 1..20||count==0)return null
                val name=if(kind==14&&words[3]==4)"Potted adult tree" else IslandFeedback.itemName(kind)
                val title=when(kind){8->"Plant sunpear ×$count";20->"Release copperwake at shore";14->"Replant $name";else->"$name ×$count"}
                choices.add(SnackPocketChoice(index,word,false,title))
                if(kind==8){
                    fruit+=count
                    if(words[1]<3)choices.add(SnackPocketChoice(index,word,true,"Eat a sunpear · +1 landscaping charge"))
                }
            }
            if(fruit!=words[2])return null
            return SnackPocketMenu(words[1],choices)
        }
    }
}

data class ToolRingOption(val id:Int,val name:String,val owned:Boolean,val active:Boolean)
data class ToolRingMenu(val expected:Int,val options:List<ToolRingOption>){
    companion object{
        fun decode(words:IntArray):ToolRingMenu?{
            if(words.size<4||words[0]!=1||words[3]!=0||words[1] !in listOf(0,1,2,3,4,5,256)||words[2] !in 1..63||words[2] and 1==0)return null
            val active=words[1]
            if(active<6&&words[2] and (1 shl active)==0)return null
            val names=listOf("Hands","Twig rod","Watering can","Twig shovel","Twig net","Stone axe")
            return ToolRingMenu(active,names.mapIndexed{i,name->ToolRingOption(i,name,words[2] and (1 shl i)!=0,i==active)})
        }
        fun from(session:IslandSession):ToolRingMenu?{
            val words=IntArray(4);if(!session.fillToolRing(words))return null
            return decode(words)
        }
    }
}
