package org.intrepion.driftwillow

/** Presentation-only original strings for stable native feedback; no game-rule duplication. */
object IslandFeedback {
    fun itemName(id:Int):String=when(id){
        1->"Shell";2->"Twig";3->"Fishing rod";4->"Silverfin";5->"Moonstripe";6->"Dawnbell"
        7->"Watering can";8->"Sunpear";9->"Shovel";10->"Fossil";11->"Net";12->"Cedarwing"
        13->"Amber lantern moth";14->"Potted sapling";15->"Cedar bench";16->"Stone";17->"Axe";18->"Wood";19->"Coastal lantern"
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
            1->pick(listOf("Equip a fishing rod first.","Face the water.","Cast the line. Watch for a bite.","Too early.","Caught a silverfin!","Pockets full; fish released.","Caught a moonstripe!"),code)
            2->if(code>0)"Watered $code garden ${if(code==1)"bed" else "beds"}." else "No thirsty plants in reach."
            3->pick(listOf("The shovel is not ready.","Dug a hole.","Filled the hole.","That ground cannot be dug.","Found a fossil!","Pockets full; fossil remains.","Lifted a sapling.","Cannot carry another sapling.","Cleared an empty flower bed.","A plant is still growing here.","Loosened a stone.","Pick up the loose stone first.","This rock is finished for today."),code)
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
    fun improvementName(id:Int):String=pick(listOf("Cedar bench","Cottage expansion","Decor palettes","Landscape permit","Wardrobe","Pocket expansion","Invite Mira"),id)
    fun improvementPrice(id:Int,cost:Int):String=when(id){
        in 0..3->"$cost coins";4,5->"$cost island stamps";6->"Free";else->"Unavailable"
    }
    fun improvement(id:Int,code:Int):String=when(code){
        1->"Ready";2->"Face the cottage counter";3->"Already owned"
        4->if(id==6)"No suitable site" else if(id in 4..5)"Need more island stamps" else "Need more coins"
        5->if(id==6)"Expand your cottage first" else "Pockets full"
        else->"Unavailable"
    }
    fun landscapeMaterial(id:Int):String=when(id){1->"Packed earth";2->"Flagstone";3->"Boardwalk";else->"Unknown material"}
    fun pocket(item:Int,code:Int):String=when(item){
        3,7,9,11,17->when(code){1->"${itemName(item)} equipped.";2->"${itemName(item)} stowed.";else->"That tool is unavailable."}
        15,19->if(code==1)"Placed the ${itemName(item).lowercase()}." else "Cannot place that item here."
        6,8,14->if(code==1)"Planted the ${itemName(item).lowercase()}." else "Cannot plant that item here."
        else->"That pocket selection is unavailable."
    }
}
