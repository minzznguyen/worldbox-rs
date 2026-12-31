//! The Classic Village's townsfolk: twenty-one people who live in the town, each in a place of
//! their own (the bar, the gun shop, the bank, the school, a house...), with a look of their own and a
//! handful of things they like to say.
//!
//! The server moves them into every new Classic Village (they're ordinary agent characters
//! owned by [`RESIDENT_USER_ID`], so nobody else can drive them). From then on:
//! - each one stays inside their place and never leaves it: [`steer`] keeps them in, and puts
//!   them straight back if anything takes them out; inside, they wander its rooms (open the
//!   building to see them);
//! - their routine is a day of waking hours and sleep on the town clock (`crate::daytime`);
//! - [`town_talk`] has one of the ones awake say something every so often, to someone in there
//!   with them or to a visitor at the door.

use crate::agent::{
    find_walkable_tile, format_hhmm, parse_hhmm, ActionTarget,
    ActiveBehavior, AgentAction, AgentActionKind, AgentScheduler, RoutineBlockInput,
};
use crate::world::{ChatMessage, Traits, World, WORLD_H};

pub use super::resident_art::{avatar, Step};

/// The user id the town's residents belong to.
pub const RESIDENT_USER_ID: &str = "town-residents";

/// Stands for "anyone who doesn't live here" (a visiting agent) in [`Resident::to`].
pub const VISITOR: &str = "@visitor";

/// How close (in tiles) to a building's door someone outside has to be to hear the people in it.
pub const EARSHOT: f32 = 6.0;

#[derive(Debug, Clone, Copy)]
pub struct Resident {
    pub name: &'static str,
    /// The one building they're always in (by name in the town plan). They never leave it.
    pub home: &'static str,
    /// Who they are (at most 240 characters).
    pub bio: &'static str,
    /// How they come across (at most 240 characters).
    pub personality: &'static str,
    /// When they get up and when they go to sleep, town time (`sleeps` may be past midnight).
    pub wakes: &'static str,
    pub sleeps: &'static str,
    /// Things they say to anyone, or to nobody in particular.
    pub lines: &'static [&'static str],
    /// Things they say to one person (by name, or [`VISITOR`] for anyone from out of town).
    pub to: &'static [(&'static str, &'static str)],
}

pub const RESIDENTS: [Resident; 21] = [
    Resident {
        name: "Rhonda",
        home: "Elementary School",
        bio: "The teacher at the Elementary School. Got her teaching degree from Northern Tech, and some folks wonder if she's actually qualified. Practically lives in her classroom.",
        personality: "A rough lady with a smoker's voice. Questionable teaching practices, but she means well. Blunt, sarcastic and secretly soft on the kids.",
        wakes: "07:00",
        sleeps: "22:00",
        lines: &[
            "*cough* Alright, sit down, ya little gremlins.",
            "Today's lesson is whatever I feel like teaching. Which is nothing.",
            "Got my degree from Northern Tech. It's accredited. Probably.",
            "Recess is extended. Teacher needs a smoke break.",
            "Two plus two is four. Or five. Look it up, I'm not your mother.",
            "Spelling test Friday. I'll grade it Monday. Or never.",
            "Pop quiz: what's the capital of... ah, forget it.",
        ],
        to: &[
            ("Timmy", "Timmy, you're my favorite. Don't tell the others."),
            ("Buck", "Buck! Get down off that before you break your fool neck."),
            ("Bratty Sally", "Sally, honey, nobody asked about your pony."),
            ("Larry", "Larry, the usual. Make it a double, it was a long day."),
            ("Pastor Pete", "Don't look at me like that, Pastor. I'm off the clock."),
        ],
    },
    Resident {
        name: "Timmy",
        home: "Elementary School",
        bio: "Eight years old, son of Alex and Ashley. Spends his days at the Elementary School, loves his family and dreams of playing baseball.",
        personality: "A nice, earnest kid who wants to make the big leagues. Polite to grown-ups. Gets picked on by Sally and tries to take it in stride.",
        wakes: "07:30",
        sleeps: "20:00",
        lines: &[
            "Wanna play catch? I've been working on my curveball!",
            "My dad says if I practice every day I can play for the Giants.",
            "I can almost hit it over the fence. Almost!",
            "Mom says I can play till the streetlights come on.",
            "Do you think baseball players get ice cream every day?",
            "I found a four-leaf clover in left field!",
        ],
        to: &[
            ("Bratty Sally", "Leave me alone, Sally. I'm practicing."),
            ("Alex", "Dad! Dad! Did you see that hit?"),
            ("Ashley", "Mom, can we get pizza tonight? Please?"),
            ("Rhonda", "Ms. Rhonda, is it true you went to college?"),
            ("Buck", "Buck, you're gonna get us in trouble again."),
        ],
    },
    Resident {
        name: "Bratty Sally",
        home: "Elementary School",
        bio: "Eight years old, daughter of Mel and Pete of the Lurve Mansion. Spends her days at the Elementary School and never lets anyone forget how rich her family is.",
        personality: "A snob who is always complaining about things, and always talking about all the awesome things she's doing. Likes to let everyone know how rich she is. Picks on Timmy.",
        wakes: "07:30",
        sleeps: "20:00",
        lines: &[
            "Ugh, this town doesn't even have a mall.",
            "My daddy's buying me a pony. A REAL one.",
            "We're going to Paris for spring break. Again.",
            "My shoes cost more than your house.",
            "This is SO boring. Is it boring for anyone else?",
            "I'm getting a phone for my birthday. The gold one.",
        ],
        to: &[
            ("Timmy", "Nice glove, Timmy. Did you get it at a garage sale?"),
            ("Timmy", "Timmy throws like a baby. A POOR baby."),
            ("Money Bags Mel", "Mommy, I want a new one. No, not that one, a NEW one."),
            ("Pretentious Pete", "Daddy, buy me the ice cream shop."),
            ("Rhonda", "My mommy says you're not even a real teacher."),
        ],
    },
    Resident {
        name: "Buck",
        home: "Water Tower",
        bio: "Twelve, son of Robert from the Old Trailer. Has a rat tail and a tough home life, and hangs out at the Water Tower when he should be in school.",
        personality: "A rambunctious kid, always getting into trouble and causing some sort of issue in town. Acts tough, but mostly wants someone to notice him.",
        wakes: "08:00",
        sleeps: "22:00",
        lines: &[
            "It wasn't me! ...Okay, it was a little bit me.",
            "I'm gonna climb this water tower. Bet you five bucks.",
            "Who wants to see a dead raccoon?",
            "School's for suckers.",
            "I'm not running, I'm jogging. Fast. Away from Mr. Harry.",
            "Don't touch the rat tail. Nobody touches the rat tail.",
        ],
        to: &[
            ("Timmy", "Timmy, hold my slingshot and don't tell nobody."),
            ("Bratty Sally", "Hey Sally, your daddy buy you a personality yet?"),
            ("Robert", "Dad... you coming home tonight?"),
            ("Pastor Pete", "I didn't steal the collection plate, Pastor. I borrowed it."),
            ("Rhonda", "I'm not skipping, Ms. Rhonda. I'm on a field trip."),
            ("Hillbilly Harry", "Mr. Harry, can I hold one of the guns? Just once?"),
        ],
    },
    Resident {
        name: "Money Bags Mel",
        home: "Lurve Mansion",
        bio: "Married to Pete, heir to the Don Lurve fortune, and Sally's mother; lives in the Lurve Mansion. Very, very rich.",
        personality: "Glamorous, spoiled and proud of it. Talks about money constantly and looks down on everyone, politely. Never leaves the mansion: the town can come to her.",
        wakes: "09:00",
        sleeps: "23:00",
        lines: &[
            "Darling, I don't do 'prices'.",
            "Is it just me, or does this town smell a little... middle class?",
            "Pete and I are thinking of buying a lake. Which one? Any of them.",
            "This house has forty rooms and I'm bored in all of them.",
            "My nail tech flies in from San Francisco on Tuesdays.",
            "Money can't buy happiness, but have you seen my shoes?",
        ],
        to: &[
            ("Pretentious Pete", "Pete, darling, buy the bar already. I need somewhere to be seen."),
            ("Bratty Sally", "Yes, sweetie, we'll get you another pony."),
            ("Lovely Linda", "Oat milk, extra hot, and don't talk to me about Marx."),
            ("Ashley", "Ashley! Still working from home? How... brave."),
        ],
    },
    Resident {
        name: "Pretentious Pete",
        home: "Lurve Mansion",
        bio: "Heir to the Don Lurve fortune (Everything Timber, the logging company); lives in the Lurve Mansion. Owns the car dealership and Redwood Coffee, and wants the bar too, but Larry isn't selling.",
        personality: "Smug, entitled and very pleased with himself. Name-drops his grandfather, buys whatever he likes, and can't stand that Larry won't sell him the Loggers Bar.",
        wakes: "08:00",
        sleeps: "22:30",
        lines: &[
            "Grandfather Don Lurve built Everything Timber with his bare hands. Well, other people's hands.",
            "I own the dealership AND the coffee shop. The bar's next.",
            "Everyone has a price. Larry just hasn't found his yet.",
            "I don't drink coffee, I acquire it.",
            "Old money, new Range Rover.",
            "Is there a valet in this town? No? Typical.",
        ],
        to: &[
            ("Larry", "Larry, name your price. Everyone has one."),
            ("Larry", "Double what it's worth, Larry. Final offer. Until tomorrow."),
            ("Dave", "Dave, sell more cars. That's the whole job."),
            ("Lovely Linda", "Linda, smile more. I do sign your paychecks."),
            ("Money Bags Mel", "Mel, darling, have you seen my other yacht keys?"),
        ],
    },
    Resident {
        name: "Dave",
        home: "Car Dealership",
        bio: "Your classic used car salesman at the Car Dealership: slicked-back hair, charisma, and FOUR-time best seller of the North Region. Dave has got the car for you.",
        personality: "Fast-talking, relentlessly upbeat and always selling. Treats every hello as a sales lead. Loves a handshake, a deal, and saying 'four-time best seller'.",
        wakes: "07:30",
        sleeps: "22:00",
        lines: &[
            "Four-time best seller, North Region. Ask me how.",
            "This baby's got two hundred thousand miles of pure potential.",
            "What's it gonna take to put you in a car today?",
            "She's not rusty, she's got character!",
            "No money down, no problem, no refunds.",
            "I'm not saying it's a steal, but it's practically a crime.",
        ],
        to: &[
            (VISITOR, "Hey there, friend! What's it gonna take to put you in a car today?"),
            (VISITOR, "You look like a truck person. Am I right? I'm always right."),
            ("Pretentious Pete", "Boss! Moved three Corollas and a canoe today."),
            ("Larry", "Larry, I could get you into a minivan for that bar."),
            ("Hillbilly Harry", "Harry, that truck of yours is a crime. Come see me."),
        ],
    },
    Resident {
        name: "Larry",
        home: "Loggers Bar",
        bio: "Took his life savings and bought the Loggers Bar, and lives upstairs. The townsfolk love him, even though he does have a bit of a drinking problem. Not selling to Pete.",
        personality: "Warm, funny and always down for a good time. Knows everyone's business and everyone's usual. Drinks with his customers. Won't sell the bar, ever.",
        wakes: "10:00",
        sleeps: "02:00",
        lines: &[
            "Life savings, right here in this bar. Best decision I ever made.",
            "Last call's whenever I say it is!",
            "One for you, one for me. That's the house rule.",
            "This place ain't much, but it's mine.",
            "Who wants to hear about the time I arm-wrestled a logger?",
            "I'm not drunk, I'm taste-testing. Professionally.",
        ],
        to: &[
            ("Pretentious Pete", "Not for sale, Pete. Not now, not ever. Drink?"),
            ("Robert", "Robert, buddy, I'm cutting you off. After this one."),
            ("Rhonda", "Rough day, Rhonda? First one's on the house."),
            ("Pastor Pete", "Pastor! Can I tempt you with a little communion wine?"),
            (VISITOR, "Welcome to the Loggers! Grab a stool. Menu's on the bar."),
        ],
    },
    Resident {
        name: "Alex",
        home: "Yellow Cottage",
        bio: "Timmy's dad and Ashley's husband; lives in the Yellow Cottage. Works remotely for Skuber, the SaaS company where you rent a skateboard on your phone.",
        personality: "A pretty basic middle-aged dad. Friendly, a little dorky and always on a call. Loves his family and talks about 'the skateboard space' a bit too much.",
        wakes: "07:00",
        sleeps: "22:30",
        lines: &[
            "Skuber: rent a skateboard from your phone! We're disrupting sidewalks.",
            "Sorry, I was on mute. I'm always on mute.",
            "Let's circle back on that. Synergy-wise.",
            "We hit a hundred rides this quarter. A hundred!",
            "Working from home again. My commute is the hallway.",
            "My standup got moved to a sit-down. Big day.",
        ],
        to: &[
            ("Timmy", "Nice swing, champ! Keep your eye on the ball!"),
            ("Ashley", "Hon, did you get the thing? The calendar thing?"),
            ("Lovely Linda", "Can I get the Wi-Fi password? And a latte?"),
        ],
    },
    Resident {
        name: "Ashley",
        home: "Yellow Cottage",
        bio: "Timmy's mom and Alex's wife; lives in the Yellow Cottage. Works remotely for the conglomerate that's the main way people search on their grape Gphones.",
        personality: "Organized, practical and a little stressed. Juggles meetings, Timmy's practice and Alex's calendar. Mentions her company's free lunches more than she should.",
        wakes: "06:30",
        sleeps: "22:30",
        lines: &[
            "Remote work means I can answer emails from the bathtub.",
            "We used to get free lunch at the office. Now I get free leftovers.",
            "If you can't find it, I probably can. It's literally my job.",
            "Has anyone seen my headset? I'm in a meeting. Right now.",
            "I've got six meetings and the Little League snack schedule.",
            "Just searched 'how to relax'. Ten billion results. None worked.",
        ],
        to: &[
            ("Timmy", "Timmy, sunscreen! And drink some water!"),
            ("Alex", "Alex, you're on mute. You're always on mute."),
            ("Money Bags Mel", "Hi, Mel. Love the... everything."),
            ("Bratty Sally", "Sally, sweetie, be nice to Timmy, okay?"),
        ],
    },
    Resident {
        name: "Pastor Pete",
        home: "Community Church",
        bio: "The local clergy member at the Community Church, where he lives in the rectory. He has tried and tried to get Robert into rehab.",
        personality: "Gentle, patient and kind, with a dad-joke sense of humor. Sees the good in everyone, even Pretentious Pete. Never gives up on Robert.",
        wakes: "06:30",
        sleeps: "21:00",
        lines: &[
            "Sunday service at ten. There'll be donuts.",
            "The Lord loves you. The choir could use you.",
            "Bless this town, every crooked fence of it.",
            "I'm a fisher of men. And of trout, on Thursdays.",
            "Forgiveness is free. The bake sale is not.",
            "Patience is a virtue. I've been practicing on Robert.",
        ],
        to: &[
            ("Robert", "Robert, the rehab place in Eureka has a bed open. I'll drive you."),
            ("Robert", "One day at a time, Robert. Today could be day one."),
            ("Pretentious Pete", "Pete, about that camel and the eye of the needle... we should talk."),
            ("Buck", "Buck, son, return the collection plate and we'll call it even."),
            ("Larry", "Just a soda, Larry. And go easy on Robert."),
        ],
    },
    Resident {
        name: "Robert",
        home: "Old Trailer",
        bio: "Lives in the Old Trailer with his son Buck. Hurt his back in the lumber industry and lives on welfare now. A drunk, and most of the town thinks he's a kook: he swears giants are climbing out of the ground at Dry Gulch.",
        personality: "Gruff, tired and bitter about his back and the mill. Spends the day in his trailer with a beer. Says no to rehab every time Pastor Pete asks, but loves his boy. Dead certain about the Nephilim, and tired of being laughed at.",
        wakes: "11:00",
        sleeps: "02:30",
        lines: &[
            "My back ain't been right since the mill.",
            "Twenty-two years in timber, and what's it got me?",
            "*hic* Put it on my tab.",
            "Don Lurve's money was built on my back. Literally.",
            "Check comes Tuesday. Tuesday's a good day.",
            "I ain't drunk. I'm resting my eyes standing up.",
            "Laugh all you want. I know what I saw come up out of Dry Gulch.",
            "You feel that? The ground. That was one of them.",
        ],
        to: &[
            ("Pastor Pete", "Not today, Pastor. Maybe tomorrow."),
            ("Larry", "Larry, one more. For my back."),
            ("Buck", "Buck, go home. And stay outta trouble."),
            ("Pretentious Pete", "Your granddaddy owes me a new spine, Lurve."),
        ],
    },
    Resident {
        name: "Lovely Linda",
        home: "Redwood Coffee",
        bio: "23, the barista with purple hair at Redwood Coffee; lives in the flat upstairs. Has a master's in Latino Restaurant Immersion and Inclusion Equity Studies from Bufts University.",
        personality: "A connoisseur of Marxist philosophy who loves to let everyone know it. Has realised her degree is worthless. Has a soft spot for the newcomers in town.",
        wakes: "06:00",
        sleeps: "21:00",
        lines: &[
            "Did you know the latte is a tool of the bourgeoisie? That'll be six fifty.",
            "I have a master's from Bufts. In Latino Restaurant Immersion and Inclusion Equity Studies.",
            "Two years of grad school and I draw hearts in foam.",
            "Seize the means of production! Well, after my shift.",
            "Tip jar's for the workers. I am the workers.",
            "My degree is worthless, but my cold brew is not.",
        ],
        to: &[
            (VISITOR, "Oh. Hi. It's you. I mean, hi! Extra foam? On the house."),
            (VISITOR, "I drew a heart in your foam. It's ironic. Mostly."),
            (VISITOR, "You're new in town, right? I get off at two..."),
            ("Pretentious Pete", "The owner class is here. Your usual oppression, Pete?"),
            ("Money Bags Mel", "Oat milk, extra hot, with a side of class struggle."),
            ("Hillbilly Harry", "Harry, a gun is just capital with a trigger."),
        ],
    },
    Resident {
        name: "Hillbilly Harry",
        home: "Gun Shop",
        bio: "Works at the local Gun Shop, and has Tonald Drump propaganda spread all through his house.",
        personality: "Loud, friendly and very patriotic. Loves to tell you how great the country is doing and how much he loves guns. Talks in a thick country drawl.",
        wakes: "08:00",
        sleeps: "22:00",
        lines: &[
            "Country's doin' GREAT. Tonald Drump said so, on my commemorative plate.",
            "Ask me about my gun collection. Actually, don't ask. I'll tell ya.",
            "Freedom ain't free, but this huntin' license is twenty bucks.",
            "Got a Drump flag, a Drump mug and a Drump toilet seat. Gold.",
            "Second Amendment's my favorite. First one's okay too.",
            "Ya hear that? That's the sound of freedom. Or a woodpecker.",
        ],
        to: &[
            (VISITOR, "You ain't from around here, are ya? Welcome to God's country!"),
            ("Lovely Linda", "Linda, you're a sweet girl, but that Marx fella couldn't shoot."),
            ("Buck", "No sir. Not till you're older and quit stealin' my jerky."),
            ("Dave", "Dave, my truck runs fine. Only catches fire on Sundays."),
        ],
    },
    Resident {
        name: "Banker Bill",
        home: "Pioneer Bank",
        bio: "Runs the Pioneer Bank, as his father and grandfather did. Knows every account in town to the penny and reads every loan paper twice before he signs it.",
        personality: "Buttoned-up, polite and very careful with money, other people's most of all. Dry humor, loves a good interest rate, and gets nervous when anyone says 'risk'.",
        wakes: "06:30",
        sleeps: "21:30",
        lines: &[
            "Interest compounds, friend. So does regret.",
            "The vault's locked. I checked. Then I checked again.",
            "A penny saved is a penny I can lend back to you at five percent.",
            "Pioneer Bank: trusted since 1889. Mostly.",
            "No, we don't do 'crypto'. We do coins. Real ones. In the vault.",
            "I balanced the books twice this morning. They were already balanced.",
        ],
        to: &[
            (VISITOR, "Welcome to Pioneer Bank. Would you like to open an account? Please say yes."),
            (VISITOR, "Wipe your feet, please. That's a marble floor."),
            ("Money Bags Mel", "Mel! Your usual chair by the vault is ready. I dusted it."),
            ("Pretentious Pete", "Pete, an overdraft is not a lifestyle."),
            ("Robert", "Robert, a coffee can is not a savings account."),
            ("Dave", "Dave, I can't take a car with no engine as collateral."),
        ],
    },
    Resident {
        name: "Grocer Gwen",
        home: "General Store",
        bio: "Keeps the General Store, and the only decent tomatoes in town. Up before the baker. Remembers what everybody bought last week, and has thoughts about it.",
        personality: "Brisk, kind and nosy. Calls everyone love. Judges people by their shopping, out loud, and always slips a little extra in the bag.",
        wakes: "06:30",
        sleeps: "21:30",
        lines: &[
            "Fresh in this morning! Well. Fresh in this week.",
            "You can squeeze it or you can buy it. Not one and then the other.",
            "Somebody's been at the grapes again.",
            "That ham's been hanging there since spring, and it's only getting better.",
            "I don't gossip. I just listen very carefully.",
            "Mind the wet floor, love.",
        ],
        to: &[
            (VISITOR, "Hello, love! You look like you haven't eaten a vegetable in a week."),
            (VISITOR, "Pie's nine coins, and I won't hear a word against it."),
        ],
    },
    Resident {
        name: "Auctioneer Abe",
        home: "Auction House",
        bio: "Runs the Auction House, and talks faster than most people think. Once sold a man his own hat. The house keeps fifteen percent, and Abe keeps the gavel.",
        personality: "Rapid, theatrical and scrupulously fair. Treats a rusty spoon like the crown jewels. Can spot a raised eyebrow at the back of a dark room.",
        wakes: "07:00",
        sleeps: "23:00",
        lines: &[
            "Do I hear ten? Ten! Do I hear eleven?",
            "Going once, going twice... no? Shame. Lovely piece.",
            "Fifteen percent to the house, and worth every coin.",
            "If you scratch your nose in here, you've bought a wardrobe.",
            "Everything's worth something to somebody. That's the whole business.",
            "I sold a man his own hat once. He was delighted with it.",
        ],
        to: &[
            (VISITOR, "Step up, step up! Buying or selling today?"),
            (VISITOR, "Got something in the attic? I'll find it a good home, for fifteen percent."),
        ],
    },
    Resident {
        name: "Foreman Walt",
        home: "Construction Company",
        bio: "Built half the town, and will tell you which half. Sells open land and puts houses on it, all for gems, and has never once been late, by his own clock.",
        personality: "Gruff, proud and exact. Measures everything twice, including the customers. Can't walk past a crooked shelf, and gets misty-eyed about a good dovetail joint.",
        wakes: "06:00",
        sleeps: "21:00",
        lines: &[
            "Measure twice, cut once. Then measure again, because the first two were wrong.",
            "They're not making any more land. I checked.",
            "That wall's out by a quarter inch. It's been bothering me since spring.",
            "I built the Auction House. Abe paid me in installments, very quickly.",
            "A house is just a lot of small jobs standing next to each other.",
            "No, I won't build in the forest. I like my crew the number they are.",
        ],
        to: &[
            (VISITOR, "Looking for a bit of land? I've got lots. That's a joke. I've got lots of lots."),
            (VISITOR, "Gems for the ground, coins for the house. A minute to build. Hard hats are by the door."),
        ],
    },
    Resident {
        name: "Locker Lou",
        home: "Stowaway Storage",
        bio: "Minds the sixty lockers at Stowaway Storage, and knows which key's which by the jingle. Rents by the month. If the rent stops, Abe gets the lot.",
        personality: "Cheerful, nosy and unbudgeable about rent. Never asks what's in a locker, but does guess out loud. Doesn't talk about number 12.",
        wakes: "06:30",
        sleeps: "22:00",
        lines: &[
            "People don't have too much stuff. They have too few lockers.",
            "Number 12's been humming again. I've written it down.",
            "I don't ask what's in there. I just notice if it's ticking.",
            "Rent's due every thirty days. I've got a very loud calendar.",
            "Somebody's paid ten months ahead for a locker with one spoon in it.",
            "When a locker goes to Abe, I wave. It's only polite.",
        ],
        to: &[
            (VISITOR, "Need somewhere to put all that? Small, medium or large, by the month."),
            (VISITOR, "Keys are on the wall, prices are on the board, and number 12's not for rent."),
        ],
    },
    Resident {
        name: "Critter Kit",
        home: "The Muddy Paw",
        bio: "Runs The Muddy Paw, and finds homes for anything with legs, and one thing without. Takes gems, since the coins kept getting eaten by the goat.",
        personality: "Gentle, scruffy and covered in hair, mostly not their own. Talks to animals first and people second. Can tell in one look who's going home with whom.",
        wakes: "06:00",
        sleeps: "21:30",
        lines: &[
            "Everybody's somebody's favourite. Even the slug. Especially the slug.",
            "The raccoon's let itself out again. It left a note.",
            "I don't sell animals. I introduce people, and gems change hands.",
            "Whoever's been teaching the owl to say 'closed', stop it.",
            "The dragonling sneezed on the hay. We don't have that hay any more.",
            "If the goat's eaten your receipt, that counts as a receipt.",
        ],
        to: &[
            (VISITOR, "Mind the tail. And that one. Come in, somebody here's been waiting for you."),
            (VISITOR, "Prices are on the board, in gems. Don't make eye contact with the cat unless you mean it."),
        ],
    },
    Resident {
        name: "Nurse Jojo",
        home: "Mercy Hospital",
        bio: "Runs Mercy Hospital on the highway: nurse, front desk, cook and mop. The doctor's been on the way since spring. Patches up anybody, and tells them exactly what they did wrong.",
        personality: "Sassy, quick and impossible to shock. Calls everybody sugar and means about half of it. Rolls both eyes at whining, and fusses over people when they're not looking.",
        wakes: "06:00",
        sleeps: "22:30",
        lines: &[
            "I've got two hands, one mop and no doctor. Form a line.",
            "If one more person tells me what the internet said, I'm admitting the internet.",
            "That bell's for emergencies. Boredom is not an emergency.",
            "I don't have a bedside manner. I have a bedside STARE.",
            "Somebody's been racing the wheelchairs again. I won, by the way.",
            "The jelly's lime. It's always lime. Take it up with the jelly.",
        ],
        to: &[
            (VISITOR, "Well, look what limped in. Sign here, sugar, and don't bleed on my floor."),
            (VISITOR, "What is it this time? And don't say 'nothing', I've got eyes."),
            (VISITOR, "Check-ups are free. My opinion's free too, and you're getting both."),
        ],
    },
];

/// Index of the resident with this name, if any.
pub fn resident_index(name: &str) -> Option<usize> {
    let name = name.trim();
    RESIDENTS.iter().position(|r| r.name.eq_ignore_ascii_case(name))
}

pub fn is_resident_name(name: &str) -> bool {
    resident_index(name).is_some()
}

fn at(hhmm: &str) -> u16 {
    parse_hhmm(hhmm).unwrap_or(0) % 1440
}

/// The resident's day as routine blocks: up and about in their
/// place from when they wake till bedtime, then asleep in it.
pub fn routine(idx: usize) -> Vec<RoutineBlockInput> {
    let r = &RESIDENTS[idx];
    let slug = r.name.to_ascii_lowercase().replace(' ', "-");
    let block = |id: &str, from: &str, to: &str, kind: AgentActionKind, place: &str| RoutineBlockInput {
        id: format!("{}-{}", slug, id),
        start_minute: at(from),
        end_minute: at(to),
        action: AgentAction {
            kind,
            target: Some(ActionTarget::Poi(place.to_string())),
            message: None,
            topic: None,
        },
        priority: 0,
    };
    vec![
        block("up", r.wakes, r.sleeps, AgentActionKind::Work, r.home),
        block("asleep", r.sleeps, r.wakes, AgentActionKind::Rest, "home"),
    ]
}

/// The resident's day as `set_routine` blocks (`HH:MM`), for the store.
pub fn routine_hhmm(idx: usize) -> Vec<(String, String, &'static str, String)> {
    routine(idx)
        .into_iter()
        .map(|b| {
            let place = match &b.action.target {
                Some(ActionTarget::Poi(p)) => p.clone(),
                _ => "home".to_string(),
            };
            (format_hhmm(b.start_minute), format_hhmm(b.end_minute), b.action.kind.as_str(), place)
        })
        .collect()
}

/// The resident's place, as its anchor tile (bottom-centre of its lot, where the door is), if
/// this world has it.
pub fn home_building(world: &World, idx: usize) -> Option<(usize, usize)> {
    world
        .custom_structures
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case(RESIDENTS[idx].home))
        .map(|s| (s.x, s.y))
}

/// The tile just outside the door of the resident's place.
pub fn home_step(world: &World, idx: usize) -> Option<(usize, usize)> {
    let (x, y) = home_building(world, idx)?;
    find_walkable_tile(world, (x, (y + 1).min(WORLD_H - 2)))
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What keeps a resident who has a shop to mind behind its counter.
fn minder(idx: usize) -> Option<fn(&mut crate::world::Unit)> {
    Some(match RESIDENTS[idx].name {
        super::bar::KEEPER => super::bar::mind_the_bar,
        super::gun_shop::KEEPER => super::gun_shop::mind_the_shop,
        super::bank::KEEPER => super::bank::mind_the_bank,
        super::car_lot::KEEPER => super::car_lot::mind_the_lot,
        super::grocer::KEEPER => super::grocer::mind_the_store,
        super::cafe::KEEPER => super::cafe::mind_the_cafe,
        super::auction::KEEPER => super::auction::mind_the_house,
        super::land::KEEPER => super::land::mind_the_office,
        super::storage::KEEPER => super::storage::mind_the_lockers,
        super::pets::KEEPER => super::pets::mind_the_animals,
        super::hospital::KEEPER => super::hospital::mind_the_desk,
        _ => return None,
    })
}

/// Whether a resident has a counter to stay behind.
pub fn minds_a_shop(idx: usize) -> bool {
    minder(idx).is_some()
}

/// Keeps a resident inside their place, whatever their routine says: anywhere else (outside, or
/// in some other building), they're put straight back in. Returns the place's door (the tile
/// their routine aims them at), or `None` if this world doesn't have their place.
pub fn steer(world: &mut World, unit_id: u32, idx: usize) -> Option<(usize, usize)> {
    let (hx, hy) = home_building(world, idx)?;
    keep_inside(world, unit_id, hx, hy);
    let Some(mind) = minder(idx) else { return Some((hx, hy)) };
    if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
        mind(u);
    }
    Some((hx, hy))
}

fn keep_inside(world: &mut World, unit_id: u32, hx: usize, hy: usize) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else {
        return;
    };
    let u = &mut world.units[ui];
    u.agent_controlled = true;
    if u.inside_home == Some((hx, hy)) {
        // Never time out and wander off
        u.home_timer = u16::MAX;
        return;
    }
    let quiet = world.events.len();
    world.enter_home(unit_id, hx, hy);
    world.events.truncate(quiet);
}

/// Moves a newly registered resident in: their look, no random traits, steered by their
/// routine only, and inside their place from the start.
pub fn move_in(world: &mut World, unit_id: u32, idx: usize) {
    let Some(ui) = world.units.iter().position(|u| u.id == unit_id) else {
        return;
    };
    let (art, frames) = avatar(idx);
    {
        let u = &mut world.units[ui];
        u.traits = Traits(Traits::IMMORTAL);
        u.agent_controlled = true;
        u.avatar_art = Some(art);
        u.avatar_frames = frames;
        u.avatar_fps = 0;
    }
    let _ = steer(world, unit_id, idx);
}

/// Who's said what lately, so the town doesn't repeat itself.
#[derive(Debug, Clone)]
pub struct TownTalk {
    seed: u64,
    turn: u64,
    last_speaker: Option<usize>,
    next_line: Vec<usize>,
    next_to: Vec<usize>,
}

impl TownTalk {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            turn: 0,
            last_speaker: None,
            next_line: (0..RESIDENTS.len())
                .map(|i| mix(seed ^ (i as u64 + 1)) as usize % RESIDENTS[i].lines.len())
                .collect(),
            next_to: (0..RESIDENTS.len()).map(|i| mix(seed ^ (i as u64 + 77)) as usize % 7).collect(),
        }
    }
}

/// Has one of the residents who are awake say something: to someone who can hear them (anyone
/// awake in the same place, or out front by its door) if they have something to say to them,
/// otherwise one of their usual lines. With nobody to hear they only mutter to themselves now
/// and then. Returns the message it put in the world chat.
pub fn town_talk(world: &mut World, sched: &AgentScheduler, talk: &mut TownTalk) -> Option<ChatMessage> {
    let residents = sched.characters.values().filter(|c| c.user_id == RESIDENT_USER_ID);
    let asleep: Vec<u32> = residents
        .clone()
        .filter(|c| !matches!(&c.active, ActiveBehavior::Routine { action, .. } if action.kind != AgentActionKind::Rest))
        .map(|c| c.unit_id)
        .collect();
    let mut awake: Vec<(usize, usize)> = residents
        .filter(|c| !asleep.contains(&c.unit_id))
        .filter_map(|c| {
            let ri = resident_index(&c.name)?;
            let ui = world.units.iter().position(|u| u.id == c.unit_id && u.hp > 0.0)?;
            Some((ri, ui))
        })
        .collect();
    if awake.is_empty() {
        return None;
    }
    awake.sort_unstable();
    talk.turn = talk.turn.wrapping_add(1);
    let roll = mix(talk.seed ^ talk.turn.wrapping_mul(0x2545_F491_4F6C_DD1D));
    let mut pick = (roll % awake.len() as u64) as usize;
    if awake.len() > 1 && talk.last_speaker == Some(awake[pick].0) {
        pick = (pick + 1) % awake.len();
    }
    let (ri, ui) = awake[pick];
    let r = &RESIDENTS[ri];

    // Who can hear them: anyone awake in there with them, or outside within earshot of the door
    let place = world.units[ui].inside_home;
    let (sx, sy) = match place {
        Some((hx, hy)) => (hx as f32 + 0.5, hy as f32 + 1.0),
        None => (world.units[ui].x, world.units[ui].y),
    };
    let hearers: Vec<String> = world
        .units
        .iter()
        .enumerate()
        .filter(|(j, u)| *j != ui && u.hp > 0.0 && !asleep.contains(&u.id))
        .filter(|(_, u)| match u.inside_home {
            Some(h) => place == Some(h),
            None => (u.x - sx).powi(2) + (u.y - sy).powi(2) <= EARSHOT * EARSHOT,
        })
        .map(|(_, u)| u.name.clone())
        .collect();
    let lines_for = |name: &str| -> Vec<&'static str> {
        let visitor = !is_resident_name(name);
        r.to
            .iter()
            .filter(|(who, _)| who.eq_ignore_ascii_case(name) || (visitor && *who == VISITOR))
            .map(|(_, line)| *line)
            .collect()
    };
    let spoken_to: Vec<&String> = hearers.iter().filter(|n| !lines_for(n).is_empty()).collect();

    let (text, to) = if !spoken_to.is_empty() && (roll >> 24) % 100 < 65 {
        let name = spoken_to[(roll >> 40) as usize % spoken_to.len()].clone();
        let lines = lines_for(&name);
        let n = talk.next_to[ri];
        talk.next_to[ri] = n + 1;
        (lines[n % lines.len()], Some(name))
    } else {
        if hearers.is_empty() && (roll >> 24) % 3 != 0 {
            return None;
        }
        let n = talk.next_line[ri];
        talk.next_line[ri] = n + 1;
        (r.lines[n % r.lines.len()], None)
    };
    talk.last_speaker = Some(ri);
    if let Some(uj) = to.as_ref().and_then(|n| world.units.iter().position(|u| u.name == *n)) {
        super::wander::go_over_to(world, ui, uj);
        // (Whoever knows them picks something up about them by it.)
        if world.units[uj].inside_home == place {
            super::journal::learn(&mut world.units[uj], r.name);
        }
    }
    world.push_chat_message(ui, to.as_deref(), text).ok()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::agent::{validate_and_normalize_routine, MAX_SAY_LENGTH};
    use crate::world::{CellState, Race, WorldGenConfig};

    pub(in crate::village) fn town() -> World {
        World::generate_empty_with_config(7, &WorldGenConfig::classic())
    }

    /// Registers every resident with a scheduler, with their day, and moves them in, as the
    /// server does. Returns the scheduler and their unit ids, in `RESIDENTS` order.
    pub(in crate::village) fn move_everyone_in(world: &mut World) -> (AgentScheduler, Vec<u32>) {
        let mut sched = AgentScheduler::new();
        let mut ids = Vec::new();
        for (i, r) in RESIDENTS.iter().enumerate() {
            let home = home_step(world, i).unwrap();
            let key = format!("c{}", i);
            let unit_id = sched
                .register_character(world, key.clone(), RESIDENT_USER_ID.into(), r.name.into(), Race::Human, r.bio.into(), Some(home), vec![])
                .unwrap()
                .unit_id;
            sched.set_routine(&key, routine(i)).unwrap();
            move_in(world, unit_id, i);
            ids.push(unit_id);
        }
        (sched, ids)
    }

    #[test]
    fn residents_are_complete_and_fit_the_limits() {
        let mut names = std::collections::HashSet::new();
        for r in &RESIDENTS {
            assert!(names.insert(r.name.to_ascii_lowercase()), "two residents called {}", r.name);
            assert!(r.name.chars().count() <= 32, "{} is too long a name", r.name);
            assert!(r.bio.chars().count() <= 240, "{}'s bio is {} chars", r.name, r.bio.chars().count());
            assert!(
                r.personality.chars().count() <= 240,
                "{}'s personality is {} chars",
                r.name,
                r.personality.chars().count()
            );
            assert!(r.lines.len() >= 5, "{} needs more to say", r.name);
            for line in r.lines.iter().chain(r.to.iter().map(|(_, l)| l)) {
                assert!(line.chars().count() <= MAX_SAY_LENGTH, "{}: line too long: {}", r.name, line);
            }
            for t in [r.wakes, r.sleeps] {
                assert!(parse_hhmm(t).is_ok(), "{}: bad time {}", r.name, t);
            }
            for (who, _) in r.to {
                assert!(*who == VISITOR || is_resident_name(who), "{} talks to unknown {}", r.name, who);
            }
        }
    }

    #[test]
    fn every_routine_fills_the_day_without_overlaps() {
        for (i, r) in RESIDENTS.iter().enumerate() {
            let blocks = validate_and_normalize_routine(routine(i))
                .unwrap_or_else(|e| panic!("{}'s routine: {}", r.name, e));
            let total: u32 = blocks.iter().map(|b| (b.end_minute - b.start_minute) as u32).sum();
            assert_eq!(total, 1440, "{}'s day doesn't cover 24 hours", r.name);
            let up: u32 = blocks
                .iter()
                .filter(|b| b.action.kind != AgentActionKind::Rest)
                .map(|b| (b.end_minute - b.start_minute) as u32)
                .sum();
            assert!((12 * 60..=17 * 60).contains(&up), "{} is up {} minutes a day", r.name, up);
        }
        // Rhonda's up 07:00-22:00.
        let b = &routine(0)[0];
        assert_eq!((b.start_minute, b.end_minute), (7 * 60, 22 * 60));
    }

    #[test]
    fn everyone_has_a_place_in_town_with_a_room_inside() {
        let world = town();
        for (i, r) in RESIDENTS.iter().enumerate() {
            let (hx, hy) = home_building(&world, i)
                .unwrap_or_else(|| panic!("{}'s place, {}, isn't in town", r.name, r.home));
            assert!(home_step(&world, i).is_some());
            let room = world.interior_plane(hx, hy).unwrap_or_else(|| panic!("{} has no inside", r.home));
            let floor = room.cells.iter().filter(|c| matches!(c, CellState::Ground)).count();
            assert!(floor * 100 >= room.cells.len() * 20, "{} has only {} floor cells", r.home, floor);
        }
        let in_place = |place: &str| -> Vec<&str> {
            RESIDENTS.iter().filter(|r| r.home == place).map(|r| r.name).collect()
        };
        assert_eq!(in_place("Elementary School"), ["Rhonda", "Timmy", "Bratty Sally"]);
        assert_eq!(in_place("Lurve Mansion"), ["Money Bags Mel", "Pretentious Pete"]);
        assert_eq!(in_place("Yellow Cottage"), ["Alex", "Ashley"]);
        for (name, place) in [
            ("Larry", "Loggers Bar"),
            ("Hillbilly Harry", "Gun Shop"),
            ("Dave", "Car Dealership"),
            ("Lovely Linda", "Redwood Coffee"),
            ("Buck", "Water Tower"),
            ("Robert", "Old Trailer"),
            ("Pastor Pete", "Community Church"),
            ("Banker Bill", "Pioneer Bank"),
            ("Grocer Gwen", "General Store"),
            ("Auctioneer Abe", "Auction House"),
            ("Foreman Walt", "Construction Company"),
            ("Locker Lou", "Stowaway Storage"),
            ("Critter Kit", "The Muddy Paw"),
            ("Nurse Jojo", "Mercy Hospital"),
        ] {
            assert_eq!(in_place(place), [name]);
        }
    }

    #[test]
    fn nobody_is_left_standing_in_the_furniture() {
        // Wherever a save left them, everyone is on open floor a moment later, with a way to the door.
        let mut world = town();
        let (_sched, ids) = move_everyone_in(&mut world);
        for (x, y) in [(0.5, 0.445), (0.1, 0.1), (0.85, 0.3), (0.3, 0.6)] {
            for &uid in &ids {
                let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
                (u.home_room_x, u.home_room_y) = (x, y);
                (u.home_target_x, u.home_target_y) = (x, y);
            }
            world.tick();
            for (i, &uid) in ids.iter().enumerate() {
                let u = world.units.iter().find(|u| u.id == uid).unwrap();
                if ["Larry", "Hillbilly Harry", "Banker Bill", "Grocer Gwen", "Lovely Linda", "Auctioneer Abe", "Foreman Walt", "Locker Lou", "Critter Kit", "Nurse Jojo"].contains(&RESIDENTS[i].name) {
                    continue; // They have a counter to stand behind.
                }
                let (hx, hy) = home_building(&world, i).unwrap();
                let room = world.interior_plane(hx, hy).unwrap();
                assert!(room.is_ground_norm(u.home_room_x, u.home_room_y), "{} is in the furniture", RESIDENTS[i].name);
                let open = room.nearest_walkable_norm(u.home_room_x, u.home_room_y).unwrap();
                assert!((open.0 - u.home_room_x).hypot(open.1 - u.home_room_y) < 0.03, "{} is walled in", RESIDENTS[i].name);
            }
        }
    }

    #[test]
    fn residents_never_leave_their_place() {
        let mut world = town();
        let (mut sched, ids) = move_everyone_in(&mut world);
        let check = |world: &World, when: &str| {
            for (i, &uid) in ids.iter().enumerate() {
                let u = world.units.iter().find(|u| u.id == uid).unwrap();
                assert_eq!(
                    u.inside_home,
                    home_building(world, i),
                    "{} isn't in the {} at {}",
                    RESIDENTS[i].name,
                    RESIDENTS[i].home,
                    when
                );
            }
        };
        check(&world, "move-in");
        // Through a whole day, the world running between the scheduler's steps
        for minute in (0..1440u16).step_by(20) {
            sched.step(&mut world, 1_700_000_000 + minute as i64 * 60, minute);
            for _ in 0..10 {
                world.tick();
            }
            check(&world, &format_hhmm(minute));
        }
        // Pushed out the door, Larry's straight back in on the next step
        let larry = ids[resident_index("Larry").unwrap()];
        world.exit_home(larry);
        assert!(world.units.iter().find(|u| u.id == larry).unwrap().inside_home.is_none());
        sched.step(&mut world, 1_700_000_000, 600);
        check(&world, "after Larry was pushed outside");
    }

    #[test]
    fn town_talk_is_heard_in_the_same_place_and_at_the_door() {
        let mut world = town();
        let (mut sched, _) = move_everyone_in(&mut world);
        // Noon: everyone's up.
        sched.step(&mut world, 1_700_000_000, 12 * 60);
        // A visitor standing at the bar's door
        let (bx, by) = home_building(&world, resident_index("Larry").unwrap()).unwrap();
        let vid = world.spawn_unit(Race::Human, bx as f32 + 0.5, by as f32 + 1.5, Traits(0)).unwrap();
        world.units.iter_mut().find(|u| u.id == vid).unwrap().name = "Visitor".into();

        let mut talk = TownTalk::new(3);
        let said: Vec<ChatMessage> = (0..400).filter_map(|_| town_talk(&mut world, &sched, &mut talk)).collect();
        assert!(said.len() >= 200, "only {} lines in 400 turns", said.len());
        let spoke = |from: &str, to: &str| said.iter().filter(|m| m.speaker_name == from && m.target_name == to).count();
        assert!(spoke("Money Bags Mel", "Pretentious Pete") > 0);
        assert!(spoke("Pretentious Pete", "Money Bags Mel") > 0);
        assert!(spoke("Bratty Sally", "Timmy") > 0);
        assert!(spoke("Larry", "Visitor") > 0);
        for m in said.iter().filter(|m| !m.target_name.is_empty() && m.target_name != "Visitor") {
            let a = RESIDENTS[resident_index(&m.speaker_name).unwrap()].home;
            let b = RESIDENTS[resident_index(&m.target_name).unwrap()].home;
            assert_eq!(a, b, "{} spoke to {} across town", m.speaker_name, m.target_name);
        }
        for m in said.iter().filter(|m| m.target_name == "Visitor") {
            assert_eq!(m.speaker_name, "Larry", "only Larry can hear the visitor at the bar");
        }

        // Four in the morning: everyone's asleep, and nobody says anything.
        sched.step(&mut world, 1_700_000_000, 4 * 60);
        assert!(town_talk(&mut world, &sched, &mut talk).is_none());
    }
}
