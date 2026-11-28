//! Per-site proof that a card's name helper reads the sentence its face prints.
//!
//! The card-level gate in `cards::guard` can only say that SOME sentence on the card supports the
//! helper. A card printing both forms passes it with either one, so the cards that print both are
//! checked here instead — at the effect, not at the helper.
//!
//! One table, one runner. Each row puts the real card's real effect on a board three times, with
//! one synthetic candidate that differs ONLY in its name: named exactly X, named `ExX` (holds X,
//! is not X), and named something unrelated. The three runs are recorded as transcripts — every
//! decision the effect raises and the ops it finally returns — and the readings are told apart by
//! which transcripts match:
//!
//! * §2-3-1-2 (exact): the lookalike must behave like the unrelated card, and the exact name must
//!   not. Writing that site as a containment read makes the lookalike behave like the exact name,
//!   which fails.
//! * §2-3-1-3 (contains): the lookalike must behave like the exact name, and neither like the
//!   unrelated card. Writing that site as an exact read makes the lookalike inert, which fails.
//!
//! All three variants share ONE card number, so the transcripts are byte-comparable and the only
//! thing that can move them is the name.

use crate::*;

/// Which reading the site under test is supposed to have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Read {
    /// §2-3-1-2 — 「X」 alone names the card.
    Exact,
    /// §2-3-1-3 — 名称に「X」を含む.
    Contains,
}

/// Where the card under test sits while its effect runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    /// A battle-area Digimon / Tamer, `self_iid` = 1.
    Battle,
    /// An Option being used from hand, `activating_hand_idx` = 0.
    Hand,
}

/// Where the candidate the effect is supposed to find sits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Where {
    Hand,
    Trash,
    /// Its own battle-area stack (iid 2).
    Battle,
    /// A digivolution card under another battle-area stack (iid 2).
    UnderOther,
    /// A digivolution card under the card under test's OWN stack (iid 1).
    UnderSelf,
}

/// The candidate's printed shape — everything about it EXCEPT its name, so the row can satisfy the
/// site's other conditions (colour, level, type, traits) and a miss can only come from the name.
struct Shape {
    card_type: CardType,
    colors: &'static [Color],
    level: Option<u8>,
    dp: Option<i32>,
    play_cost: Option<i32>,
    traits: &'static [crate::TypeTrait],
    digivolve: &'static [DigivolveReq],
}

/// An unconstrained digivolve line, so a candidate in hand or trash is a legal digivolve
/// destination for whatever host the row puts under it.
static ANY_LINE: &[DigivolveReq] = &[DigivolveReq {
    colors: &[],
    level: None,
    cost: 0,
    traits: &[],
    trait_fragments: &[],
    name: None,
    name_exact: None,
    under_name: None,
    prints_save: false,
    source_play_cost: None,
    in_text: None,
}];

const fn digimon(colors: &'static [Color], level: u8) -> Shape {
    Shape {
        card_type: CardType::Digimon,
        colors,
        level: Some(level),
        dp: Some(1000 * level as i32),
        play_cost: Some(level as i32),
        traits: &[],
        digivolve: ANY_LINE,
    }
}

static DIGIMON: Shape = digimon(&[Color::Red], 4);
static BLACK5: Shape = digimon(&[Color::Black], 5);
static PURPLE6: Shape = digimon(&[Color::Purple], 6);
static WHITE6: Shape = digimon(&[Color::White], 6);
static GREEN4: Shape = digimon(&[Color::Green], 4);
static TAMER: Shape = Shape {
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    level: None,
    dp: None,
    play_cost: Some(3),
    traits: &[],
    digivolve: &[],
};

/// One site: the card, the printed box, the reading its Japanese face asks for, the English name
/// the card file passes, and the board the runner has to build for the effect to reach it.
struct Site {
    card: &'static str,
    /// The printed box and what it picks — this is what a failure prints.
    site: &'static str,
    effect: usize,
    read: Read,
    name: &'static str,
    host: Host,
    zone: Where,
    shape: &'static Shape,
    /// Board furniture this effect needs before it can reach the name read at all.
    props: &'static [Prop],
}

/// Extra furniture a row needs. Every row already gets an opponent Digimon and Tamer.
enum Prop {
    /// A second own battle-area Digimon besides the card under test.
    OwnSpare,
    /// An own Digimon in the breeding area.
    Breeding,
    /// A specific card the printed sentence names, put where it says.
    Extra(&'static CardDef, Where),
}

/// The sites. Each is a card whose Japanese face prints BOTH a bare bracket and a
/// 名称に…を含む clause for the same name, so the card-level gate cannot tell the two apart.
static SITES: &[Site] = &[
    Site {
        card: "BT18-086",
        site: "[Security] play 1 [Lucemon] from your trash",
        effect: 0,
        read: Read::Exact,
        name: "ルーチェモン",
        host: Host::Battle,
        zone: Where::Trash,
        shape: &PURPLE6,
        props: &[],
    },
    Site {
        card: "EX10-071",
        site: "[Security] play 1 [Lucemon] from your trash",
        effect: 2,
        read: Read::Exact,
        name: "ルーチェモン",
        host: Host::Battle,
        zone: Where::Trash,
        shape: &PURPLE6,
        props: &[],
    },
    Site {
        card: "BT14-038",
        site: "[Inherited][On Deletion] place 1 [Etemon] from the trash under security",
        effect: 2,
        read: Read::Exact,
        name: "エテモン",
        host: Host::Battle,
        zone: Where::Trash,
        shape: &DIGIMON,
        props: &[],
    },
    Site {
        card: "BT17-099",
        site: "[Main] play 1 [Marcus Damon]/[Rhythm] from hand or trash for free",
        effect: 0,
        read: Read::Exact,
        name: "大門大",
        host: Host::Hand,
        zone: Where::Hand,
        shape: &TAMER,
        props: &[],
    },
    Site {
        card: "BT17-099",
        site: "[Security] play 1 card with [Marcus Damon]/[Rhythm] in its name",
        effect: 3,
        read: Read::Contains,
        name: "大門大",
        host: Host::Hand,
        zone: Where::Hand,
        shape: &TAMER,
        props: &[],
    },
    Site {
        card: "BT10-094",
        site: "[Security] play 1 [Gammamon] from hand or trash for free",
        effect: 1,
        read: Read::Exact,
        name: "ガンマモン",
        host: Host::Hand,
        zone: Where::Trash,
        shape: &DIGIMON,
        props: &[],
    },
    Site {
        card: "BT10-094",
        site: "[Main] place 1 Digimon with [Gammamon] in its name from hand under a Digimon",
        effect: 0,
        read: Read::Contains,
        name: "ガンマモン",
        host: Host::Hand,
        zone: Where::Hand,
        shape: &DIGIMON,
        props: &[Prop::OwnSpare],
    },
    Site {
        card: "EX11-033",
        site: "[When Digivolving] play 1 [Maquinamon] from hand for free",
        effect: 1,
        read: Read::Exact,
        name: "マキナモン",
        host: Host::Battle,
        zone: Where::Hand,
        shape: &GREEN4,
        props: &[],
    },
    Site {
        card: "EX11-042",
        site: "[On Play] play 1 [Maquinamon] from hand for free",
        effect: 0,
        read: Read::Exact,
        name: "マキナモン",
        host: Host::Battle,
        zone: Where::Hand,
        shape: &GREEN4,
        props: &[],
    },
    Site {
        card: "BT22-096",
        site: "[Main] play 1 [Sangomon]/[Yao Qinglan] from hand or trash for free",
        effect: 0,
        read: Read::Exact,
        name: "姚青嵐",
        host: Host::Hand,
        zone: Where::Hand,
        shape: &TAMER,
        props: &[],
    },
    Site {
        card: "BT14-097",
        site: "[Main] digivolve into a Digimon with [Sukamon] in its name in hand",
        effect: 0,
        read: Read::Contains,
        name: "スカモン",
        host: Host::Hand,
        zone: Where::Hand,
        shape: &DIGIMON,
        props: &[Prop::OwnSpare],
    },
    Site {
        card: "BT9-096",
        site: "[Main] the [Jellymon] in a Digimon's digivolution cards",
        effect: 0,
        read: Read::Exact,
        name: "ジェリーモン",
        host: Host::Hand,
        zone: Where::UnderOther,
        shape: &DIGIMON,
        props: &[],
    },
    Site {
        card: "BT10-102",
        site: "[Main] the [Angoramon] in a Digimon's digivolution cards",
        effect: 0,
        read: Read::Exact,
        name: "アンゴラモン",
        host: Host::Hand,
        zone: Where::UnderOther,
        shape: &DIGIMON,
        props: &[],
    },
    Site {
        card: "BT11-034",
        site: "[On Play] the [Dorulumon] in a Digimon's digivolution cards",
        effect: 0,
        read: Read::Exact,
        name: "ドルルモン",
        host: Host::Battle,
        zone: Where::UnderOther,
        shape: &DIGIMON,
        props: &[
            Prop::Extra(&XROS_HEART, Where::Trash),
            Prop::Extra(&OWN_TAMER, Where::Battle),
        ],
    },
    Site {
        card: "BT11-015",
        site: "[When Digivolving] the [Shoutmon] in this Digimon's digivolution cards",
        effect: 0,
        read: Read::Exact,
        name: "シャウトモン",
        host: Host::Battle,
        zone: Where::UnderSelf,
        shape: &DIGIMON,
        props: &[],
    },
    Site {
        card: "BT15-060",
        site: "[On Play] digivolve into a black Digimon with [Greymon]/[Garurumon] in its name",
        effect: 0,
        read: Read::Contains,
        name: "グレイモン",
        host: Host::Battle,
        zone: Where::Hand,
        shape: &BLACK5,
        props: &[Prop::OwnSpare],
    },
    Site {
        card: "EX6-041",
        site: "[On Play] digivolve into a [Diaboromon] in hand",
        effect: 0,
        read: Read::Exact,
        name: "ディアボロモン",
        host: Host::Battle,
        zone: Where::Hand,
        shape: &WHITE6,
        props: &[Prop::Extra(&OWN_DIABOROMON, Where::Battle)],
    },
    Site {
        card: "BT18-100",
        site: "[Main] digivolve a breeding-area Digimon into a [Lucemon] in the trash",
        effect: 0,
        read: Read::Exact,
        name: "ルーチェモン",
        host: Host::Hand,
        zone: Where::Trash,
        shape: &PURPLE6,
        props: &[Prop::Breeding],
    },
    Site {
        card: "BT13-028",
        site: "[Hand][Main] the field [Jellymon] a [TeslaJellymon] is placed under",
        effect: 0,
        read: Read::Exact,
        name: "ジェリーモン",
        host: Host::Hand,
        zone: Where::Battle,
        shape: &DIGIMON,
        props: &[Prop::Extra(&TESLA, Where::Hand)],
    },
];

/// A plain battle-area opponent Digimon, so an effect that must choose a target has one.
static FOE: CardDef = CardDef {
    number: "T479-FOE",
    name: "Foemon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
/// A plain opponent Tamer, for the boxes that name one.
static FOE_TAMER: CardDef = CardDef {
    number: "T479-FOET",
    name: "Foetamer",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
/// A plain top card to sit over a candidate that has to be a digivolution card.
static TOPPER: CardDef = CardDef {
    number: "T479-TOP",
    name: "Toppermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};

/// An [Xros Heart] Digimon in the trash — BT11-034 places one under a Tamer.
static XROS_HEART: CardDef = CardDef {
    number: "T479-XROS",
    name: "Xrosmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::XROS_HEART],
    ..CardDef::EMPTY
};
/// A plain own Tamer — BT11-034 needs somewhere to put the placed card.
static OWN_TAMER: CardDef = CardDef {
    number: "T479-OT",
    name: "Owntamer",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
/// EX6-041's §15-7 cost names one of your Digimon with [Diaboromon] in its name.
static OWN_DIABOROMON: CardDef = CardDef {
    number: "T479-DIAB",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    ..CardDef::EMPTY
};
/// BT13-028 places a [TeslaJellymon] from hand under a field [Jellymon].
static TESLA: CardDef = CardDef {
    number: "T479-TESLA",
    name: "テスラジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// The candidate's card NUMBER. Every variant shares it, so the three transcripts differ only
/// where the NAME changed something.
const CANDIDATE: &str = "T479-CAND";

/// Build the candidate with `name`. Leaked because a [`Registry`] holds `&'static CardDef` — a
/// test-only allocation, once per variant per row.
fn candidate(name: &str, shape: &Shape) -> &'static CardDef {
    let def = CardDef {
        number: CANDIDATE,
        name: Box::leak(name.to_string().into_boxed_str()),
        card_type: shape.card_type,
        colors: shape.colors,
        level: crate::CardNumber::from_option(shape.level),
        dp: crate::CardNumber::from_option(shape.dp),
        play_cost: crate::CardNumber::from_option(shape.play_cost),
        traits: shape.traits,
        digivolve: shape.digivolve,
        ..CardDef::EMPTY
    };
    Box::leak(Box::new(def))
}

fn stack(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
}

/// Put `number` where `zone` says, as a fresh stack when that is the battle area.
fn place(g: &mut Game, zone: Where, number: &str, iid: Iid) {
    match zone {
        Where::Hand => g.players[0].hand.push(number.into()),
        Where::Trash => g.players[0].trash.push(number.into()),
        Where::Battle => g.players[0].battle.push(stack(iid, &[number])),
        Where::UnderOther => g.players[0]
            .battle
            .push(stack(iid, &[number, TOPPER.number])),
        // Placed with the card under test, not on its own — see `board`.
        Where::UnderSelf => {}
    }
}

/// The board every row runs on: the card under test, one candidate, whatever furniture the row
/// asks for, and an opponent with a Digimon and a Tamer so a forced target choice always exists.
fn board(site: &Site) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 40;
    match (site.host, site.zone) {
        // The candidate IS this stack's digivolution card, so the two are placed together.
        (Host::Battle, Where::UnderSelf) => {
            g.players[0].battle.push(stack(1, &[CANDIDATE, site.card]))
        }
        (Host::Battle, _) => g.players[0].battle.push(stack(1, &[site.card])),
        (Host::Hand, _) => g.players[0].hand.push(site.card.into()),
    }
    if site.zone != Where::UnderSelf {
        place(&mut g, site.zone, CANDIDATE, 2);
    }
    let mut next = 5;
    for prop in site.props {
        match prop {
            Prop::OwnSpare => {
                g.players[0].battle.push(stack(next, &[TOPPER.number]));
                next += 1;
            }
            Prop::Breeding => {
                g.players[0].breeding.push(stack(next, &[TOPPER.number]));
                next += 1;
            }
            Prop::Extra(def, zone) => {
                place(&mut g, *zone, def.number, next);
                next += 1;
            }
        }
    }
    g.players[0].deck = vec![TOPPER.number.into(); 10];
    g.players[0].security = vec![TOPPER.number.into(); 3];
    g.players[1].battle.push(stack(10, &[FOE.number]));
    g.players[1].battle.push(stack(11, &[FOE_TAMER.number]));
    g.players[1].deck = vec![FOE.number.into(); 10];
    g.players[1].security = vec![FOE.number.into(); 3];
    g
}

/// A legal, deterministic answer to any decision — the runner is not playing well, it is only
/// keeping the effect moving so the whole run lands in the transcript.
fn stock_answer(d: &Decision) -> Answer {
    match d.kind.selection_kind() {
        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
        DecisionKind::ChooseDigimon { options, min, .. } => {
            Answer::Iids(options.iter().take(*min as usize).copied().collect())
        }
        DecisionKind::ChooseDigimonMulti { options, count, .. } => Answer::Iids(
            options
                .iter()
                .cycle()
                .take(*count as usize)
                .copied()
                .collect(),
        ),
        DecisionKind::ChooseCards { min, .. } => Answer::Indices((0..*min as usize).collect()),
        kind @ (DecisionKind::ChooseGrouped { .. } | DecisionKind::ChooseMaterials { .. }) => {
            crate::card_test_choices::first_complete_selection(kind)
        }
        DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
        DecisionKind::ChooseMode { .. } => Answer::Number(0),
        DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
        DecisionKind::ChooseRevealedRoles { roles, .. } => {
            Answer::RoleIndices(vec![Vec::new(); roles.len()])
        }
        _ => Answer::Indices(Vec::new()),
    }
}

/// Everything the effect did on this board: each decision it raised, then the ops of every step.
/// The whole point is that this is byte-comparable across the three name variants.
fn transcript(site: &Site, cand: &'static CardDef) -> String {
    let Some(def) = crate::cards::card(site.card) else {
        return format!("{} is not in the registry", site.card);
    };
    let Some(effect) = def.effects.get(site.effect) else {
        return format!("{} has no effect[{}]", site.card, site.effect);
    };
    let mut cards: Vec<&'static CardDef> = vec![def, cand, &FOE, &FOE_TAMER, &TOPPER];
    for prop in site.props {
        if let Prop::Extra(extra, _) = prop {
            cards.push(extra);
        }
    }
    let reg = Registry::new(cards);
    let g = board(site);
    let mut answers: Vec<Answer> = Vec::new();
    // Each pass surfaces exactly the first decision the accumulated answers do not cover, so the
    // passes together spell out the whole decision sequence.
    let mut log = String::new();
    for _ in 0..16 {
        let ctx = Ctx::new(
            &g,
            &reg,
            match site.host {
                Host::Battle => Some(1),
                Host::Hand => None,
            },
            Some(site.card.to_string()),
            0,
            crate::LiveEvent::TurnEnded,
            effect.when,
            None,
            None,
            match site.host {
                Host::Hand => Some(0),
                Host::Battle => None,
            },
            &answers,
            0,
        );
        match run_every_step(&crate::ActivationCtx::new(ctx), effect) {
            Ok(done) => {
                log.push_str(&done);
                return log;
            }
            Err(NeedDecision(d)) => {
                // The label is part of the question: two branches of one box can raise the same
                // KIND with different prompts (BT11-015 "delete 1" vs "delete 2").
                log.push_str(&serde_json::to_string(&d.kind).unwrap_or_default());
                log.push(' ');
                log.push_str(&serde_json::to_string(&d.prompt.label).unwrap_or_default());
                log.push('\n');
                answers.push(d.kind.selected_answer(stock_answer(&d)));
            }
        }
    }
    log.push_str("(the run did not settle)");
    log
}

/// Run the effect and keep going through its `Then` / `Paid` continuations, so a name read that
/// lives in step 2 is reached. Ordinary steps receive an empty report; each payment component
/// receives a successful fixture report, identical across the three candidate variants.
/// This isolates name matching; real payment and board changes have separate gameplay tests.
fn run_every_step(ctx: &crate::ActivationCtx<'_>, effect: &Effect) -> Result<String, NeedDecision> {
    let mut out = String::new();
    let mut outcome = effect.test_run(ctx)?;
    for _ in 0..6 {
        out.push_str(&outcome_line(&outcome));
        out.push('\n');
        outcome = match outcome {
            crate::OutcomeData::ThenSequence { then, .. } => {
                then(ctx, &crate::AppliedData::from_reports(Vec::new()))?
            }
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost, then, ..
            }) => then(
                ctx,
                &crate::AppliedData::from_reports(vec![crate::OpReportData::Took; cost.len()]),
            )?,
            _ => return Ok(out),
        };
    }
    Ok(out)
}

fn outcome_line(outcome: &Outcome) -> String {
    let (tag, ops) = match outcome {
        crate::OutcomeData::Nothing => ("nothing", Vec::new()),
        crate::OutcomeData::Sequence(ops) => ("ops", ops.clone()),
        crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: cost,
            ..
        }) => ("prevent", cost.clone()),
        crate::OutcomeData::ThenSequence { ops, .. } => ("then", ops.clone()),
        crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) => {
            ("paid", cost.clone())
        }
    };
    format!("{tag} {}", serde_json::to_string(&ops).unwrap_or_default())
}

#[test]
fn every_mixed_form_site_reads_the_sentence_its_face_prints() {
    let mut failures: Vec<String> = Vec::new();
    for site in SITES {
        let exact = transcript(site, candidate(site.name, site.shape));
        let lookalike = transcript(site, candidate(&format!("Ex{}", site.name), site.shape));
        let unrelated = transcript(site, candidate("Zzzmon", site.shape));
        let label = format!("{} {}", site.card, site.site);
        if exact == unrelated {
            failures.push(format!(
                "{label}: the card named exactly [{}] changed nothing — the runner never reached \
                 this site, so it proves nothing about it",
                site.name
            ));
            continue;
        }
        match site.read {
            Read::Exact => {
                if lookalike != unrelated {
                    failures.push(format!(
                        "{label}: §2-3-1-2 — [Ex{}] holds the name but is not it, so it must be as \
                         inert as an unrelated card here, and it is not",
                        site.name
                    ));
                }
            }
            Read::Contains => {
                if lookalike == unrelated {
                    failures.push(format!(
                        "{label}: §2-3-1-3 — 名称に「{}」を含む covers [Ex{}], and this site did not \
                         see it",
                        site.name, site.name
                    ));
                } else if lookalike != exact {
                    failures.push(format!(
                        "{label}: §2-3-1-3 — [Ex{}] and [{}] both hold the name, so this site must \
                         treat them alike, and it does not",
                        site.name, site.name
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} site(s) read a name differently from the sentence their face prints:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
