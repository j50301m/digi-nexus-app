//! Per-site proof that a card asking 「「X」の記述がある」 reads the card's TEXT, not its name.
//!
//! Each row runs one real effect twice on the same board, changing only WHICH card the candidate
//! is, and compares the two runs bit for bit:
//!
//! * the **text-only** candidate carries a real card NUMBER from the family's allowlist and a name
//!   that does not hold the token — the card the old name comparison refused;
//! * the **unrelated** candidate carries neither.
//!
//! The text-only run must differ from the unrelated one. Putting `name_contains` back at the site
//! makes the two identical, which is the mutation proof: nothing else on the board moves.
//!
//! There is no "holds the name but not the text" control for the name-keyed families, and that is
//! the rule rather than a gap: §4-23-1 counts the NAME as part of the text, so a card named
//! [VenomMyotismon] has [Myotismon] in its text by definition. The control exists only where
//! possession is keyed on something else — [Three Musketeers] and [Dark Masters] are TRAITS, so a
//! card merely NAMED after one has nothing, and [`Family::ByTrait`] rows check exactly that.

use crate::*;

/// What the family's predicate is keyed on, which decides whether a name lookalike is a hit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    /// The token is a card name: `has_*_in_text` starts with a name-contains, so a lookalike hits.
    ByName,
    /// The token is a TRAIT: a card named after it, without the trait, has nothing.
    ByTrait,
}

/// Where the card under test sits while its effect runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    /// A battle-area stack, `self_iid` = 1.
    Battle,
    /// The card being used from hand, `activating_hand_idx` = 0.
    Hand,
    /// A card in the trash acting from there (`{Trash}[Main]`).
    Trash,
    /// A battle-area stack whose TOP is the candidate and whose digivolution card is the card
    /// under test — the inherited "this Digimon with [X] in its text" shape.
    CarrierTop,
}

/// Where the candidate the effect is supposed to find sits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Where {
    Hand,
    Trash,
    /// Its own battle-area stack.
    Battle,
    /// The top cards of the deck.
    DeckTop,
    /// It IS the host stack's top — see [`Host::CarrierTop`].
    HostTop,
    /// In no zone at all: the row puts the candidate somewhere else (a seeded reveal).
    Nowhere,
}

/// The event the effect is answering.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ev {
    /// Nothing the effect reads — a plain timing.
    Plain,
    /// This card is about to be played (§7-1 `When::WouldBePlayed`).
    WouldBePlayed,
    /// The host stack is about to leave the battle area.
    WouldLeaveHost,
}

/// The candidate's printed shape — everything except its number and name, so it satisfies the
/// site's other conditions and only the identity can decide the outcome.
struct Shape {
    card_type: CardType,
    colors: &'static [Color],
    level: Option<u8>,
    dp: Option<i32>,
    play_cost: Option<i32>,
}

const fn digimon(level: u8) -> Shape {
    Shape {
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: Some(level),
        dp: Some(1000 * level as i32),
        play_cost: Some(level as i32),
    }
}

static D2: Shape = digimon(2);
static D3: Shape = digimon(3);
static D5: Shape = digimon(5);

/// One migrated site.
struct Site {
    card: &'static str,
    /// The printed box, for the failure message.
    site: &'static str,
    effect: usize,
    token: &'static str,
    family: Family,
    host: Host,
    zone: Where,
    /// How many copies of the candidate the effect needs before it does anything.
    copies: usize,
    shape: &'static Shape,
    /// A real card NUMBER on the family's allowlist whose NAME does not hold the token.
    text_only_number: &'static str,
    event: Ev,
    /// A second own battle-area Digimon the effect's COST needs, by the name the cost demands.
    spare: Option<&'static str>,
    /// Whether step 2 reads what step 1 REVEALED. The runner then seeds the board with a reveal
    /// holding the candidate and hands the continuation a report naming it. The report is the same
    /// for both variants — only the card inside the reveal differs, which is the variable. The
    /// candidate lives in the reveal, not in a zone, so such a row leaves `zone` / `copies` unused.
    seeded_reveal: bool,
}

static SITES: &[Site] = &[
    Site {
        card: "BT13-028",
        site: "[Inherited][End of Attack] return 3 [Jellymon]-text trash cards",
        effect: 1,
        token: "ジェリーモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Trash,
        copies: 3,
        shape: &D5,
        text_only_number: "EX12-033", // Amphimon — prints [Jellymon], is not named for it
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "BT16-089",
        site: "[On Deletion] play 1 Lv.5-or-lower [Myotismon]-text Digimon from the trash",
        effect: 1,
        token: "ヴァンデモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Trash,
        copies: 1,
        shape: &D2,
        text_only_number: "BT15-070", // DemiDevimon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "EX10-048",
        site: "[Would Be Played] by deleting 1 of your [Myotismon]-text Digimon, cost −4",
        effect: 0,
        token: "ヴァンデモン",
        family: Family::ByName,
        host: Host::Hand,
        zone: Where::Battle,
        copies: 1,
        shape: &D5,
        text_only_number: "EX10-047", // Arukenimon
        event: Ev::WouldBePlayed,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "EX10-054",
        site: "{Trash}[Main] by deleting 1 of your Lv.5 [Myotismon]-text Digimon, play this",
        effect: 0,
        token: "ヴァンデモン",
        family: Family::ByName,
        host: Host::Trash,
        zone: Where::Battle,
        copies: 1,
        shape: &D5,
        text_only_number: "EX10-047", // Arukenimon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "BT17-060",
        site: "[Would Be Played] place up to 13 [Diaboromon]-text trash cards under the deck",
        effect: 0,
        token: "Diaboromon",
        family: Family::ByName,
        host: Host::Hand,
        zone: Where::Trash,
        copies: 1,
        shape: &D5,
        text_only_number: "BT17-053", // Keramon
        event: Ev::WouldBePlayed,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "BT22-053",
        site: "[Inherited][Would Leave] the [Diaboromon]-text carrier does not leave",
        effect: 1,
        token: "Diaboromon",
        family: Family::ByName,
        host: Host::CarrierTop,
        zone: Where::HostTop,
        copies: 1,
        shape: &D5,
        text_only_number: "BT17-053", // Keramon
        event: Ev::WouldLeaveHost,
        spare: Some("ディアボロモン"),
        seeded_reveal: false,
    },
    Site {
        card: "BT22-057",
        site: "[Inherited][Would Leave] the [Diaboromon]-text carrier does not leave",
        effect: 1,
        token: "Diaboromon",
        family: Family::ByName,
        host: Host::CarrierTop,
        zone: Where::HostTop,
        copies: 1,
        shape: &D5,
        text_only_number: "BT17-053",
        event: Ev::WouldLeaveHost,
        spare: Some("ディアボロモン"),
        seeded_reveal: false,
    },
    Site {
        card: "BT24-052",
        site: "[Inherited][Would Leave] the [Diaboromon]-text carrier does not leave",
        effect: 2,
        token: "Diaboromon",
        family: Family::ByName,
        host: Host::CarrierTop,
        zone: Where::HostTop,
        copies: 1,
        shape: &D5,
        text_only_number: "BT17-053",
        event: Ev::WouldLeaveHost,
        spare: Some("ディアボロモン"),
        seeded_reveal: false,
    },
    Site {
        card: "BT18-083",
        site: "[When Digivolving] play 1 Lv.5-or-lower [Knightmon]-text Digimon",
        effect: 1,
        token: "ナイトモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Hand,
        copies: 1,
        shape: &D3,
        text_only_number: "BT18-058", // Kotemon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "BT19-055",
        site: "[On Deletion] reveal 3, add 1 [Knightmon]-text / [Twilight] card",
        effect: 0,
        token: "ナイトモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::DeckTop,
        copies: 1,
        shape: &D3,
        text_only_number: "BT18-058",
        event: Ev::Plain,
        spare: None,
        seeded_reveal: true,
    },
    Site {
        card: "BT22-090",
        site: "[End of Your Turn] by deleting 1 [Knightmon]-text / [CS] card, digivolve",
        effect: 1,
        token: "ナイトモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Battle,
        copies: 1,
        shape: &D3,
        text_only_number: "BT18-058",
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "EX10-027",
        site: "[On Play] return 1 [Knightmon]-text / [Bagra Army] / [Twilight] Digimon",
        effect: 0,
        token: "ナイトモン",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Trash,
        copies: 1,
        shape: &D3,
        text_only_number: "BT18-058",
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "EX10-013",
        site: "[End of Your Turn] return 5 [Lucemon]-text trash cards",
        effect: 0,
        token: "Lucemon",
        family: Family::ByName,
        host: Host::Battle,
        zone: Where::Trash,
        copies: 5,
        shape: &D5,
        text_only_number: "BT13-087", // Dynasmon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "BT15-070",
        site: "[On Play] reveal 4, add 1 [Myotismon]-text card to hand",
        effect: 0,
        token: "ヴァンデモン",
        family: Family::ByName,
        host: Host::Battle,
        // The candidate is in the seeded reveal, not in a zone — `Nowhere` says so rather than
        // naming a zone the harness never reads.
        zone: Where::Nowhere,
        copies: 0,
        shape: &D5,
        text_only_number: "EX10-047", // Arukenimon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: true,
    },
    Site {
        card: "EX10-011",
        site: "{Trash}[Main] by deleting 2 of your Lv.5+ [Myotismon]-text Digimon, play this",
        effect: 0,
        token: "ヴァンデモン",
        family: Family::ByName,
        host: Host::Trash,
        zone: Where::Battle,
        copies: 2,
        shape: &D5,
        text_only_number: "EX10-047",
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
    Site {
        card: "EX10-035",
        site: "{Hand}[Main] only while every Digimon you have has [Dark Masters] in its text",
        effect: 0,
        token: "ダークマスターズ",
        family: Family::ByTrait,
        host: Host::Hand,
        zone: Where::Battle,
        copies: 1,
        shape: &D5,
        text_only_number: "BT15-050", // Cherrymon
        event: Ev::Plain,
        spare: None,
        seeded_reveal: false,
    },
];

/// The candidate number used for every variant that must NOT be on an allowlist.
const PLAIN: &str = "T481-CAND";

/// The cost-spare's number — its NAME is the row's `spare`, because a cost naming a card
/// ("delete 1 of your other [Diaboromon]") is a §2-3-1-2 name read and stays one.
const SPARE: &str = "T481-SPARE";

/// A furniture Digimon: never a family member, never named for one.
static FILLER: CardDef = CardDef {
    number: "T481-FILL",
    name: "Fillermon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// The opponent's board, so a forced target choice always exists.
static FOE: CardDef = CardDef {
    number: "T481-FOE",
    name: "Foemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    ..CardDef::EMPTY
};

/// Build the candidate. Leaked because a [`Registry`] holds `&'static CardDef` — a test-only
/// allocation, once per variant per row.
fn candidate(number: &str, name: &str, shape: &Shape) -> &'static CardDef {
    let def = CardDef {
        number: Box::leak(number.to_string().into_boxed_str()),
        name: Box::leak(name.to_string().into_boxed_str()),
        card_type: shape.card_type,
        colors: shape.colors,
        level: crate::CardNumber::from_option(shape.level),
        dp: crate::CardNumber::from_option(shape.dp),
        play_cost: crate::CardNumber::from_option(shape.play_cost),
        ..CardDef::EMPTY
    };
    Box::leak(Box::new(def))
}

fn stack(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
}

/// The board a row runs on: the card under test, `copies` candidates where the row says, an
/// opponent Digimon, and enough deck/security that nothing runs dry.
fn board(site: &Site, number: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 40;
    match site.host {
        Host::Battle => g.players[0].battle.push(stack(1, &[site.card])),
        Host::CarrierTop => g.players[0].battle.push(stack(1, &[site.card, number])),
        Host::Hand => g.players[0].hand.push(site.card.into()),
        Host::Trash => g.players[0].trash.push(site.card.into()),
    }
    let mut iid = 20;
    for _ in 0..site.copies {
        match site.zone {
            Where::Hand => g.players[0].hand.push(number.into()),
            Where::Trash => g.players[0].trash.push(number.into()),
            Where::Battle => {
                g.players[0].battle.push(stack(iid, &[number]));
                iid += 1;
            }
            Where::DeckTop => g.players[0].deck.push(number.into()),
            Where::HostTop | Where::Nowhere => {}
        }
    }
    if site.spare.is_some() {
        g.players[0].battle.push(stack(iid, &[SPARE]));
    }
    if site.seeded_reveal {
        let mut slots = vec![Some(crate::CardInstance::from(number))];
        slots.extend(std::iter::repeat_n(
            Some(crate::CardInstance::from(FILLER.number)),
            3,
        ));
        g.owned_reveals.push(Some(crate::state::OwnedReveal {
            requested: 1,
            root: None,
            player: 0,
            slots,
            from_hand: false,
            security: None,
        }));
    }
    // Every board holds one spare hand card: several of these effects pay a hand cost before they
    // reach the text read, and an empty hand stops them at the door.
    g.players[0].hand.push(FILLER.number.into());
    // The deck is read from the END (the top), so the row's DeckTop copies stay on top.
    let mut deck = vec![crate::CardInstance::from(FILLER.number); 8];
    deck.extend(g.players[0].deck.clone());
    g.players[0].deck = deck;
    g.players[0].security = vec![FILLER.number.into(); 3];
    g.players[1].battle.push(stack(10, &[FOE.number]));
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

/// Everything the effect did on this board — every decision it raised, then the ops of every
/// step — with the candidate's own number folded to a placeholder so two DIFFERENT cards can be
/// compared. Nothing else about the two runs differs.
fn transcript(site: &Site, cand: &'static CardDef) -> String {
    let Some(def) = crate::cards::card(site.card) else {
        return format!("{} is not in the registry", site.card);
    };
    let Some(effect) = def.effects.get(site.effect) else {
        return format!("{} has no effect[{}]", site.card, site.effect);
    };
    let spare = site
        .spare
        .map(|name| candidate(SPARE, name, site.shape))
        .unwrap_or(&FILLER);
    let reg = Registry::new(vec![def, cand, spare, &FILLER, &FOE]);
    let g = board(site, cand.number);
    let event = match site.event {
        Ev::Plain => crate::LiveEvent::TurnEnded,
        Ev::WouldBePlayed => crate::LiveEvent::WouldBePlayed {
            members: vec![PlayDeclaration {
                from_zone: Some(PlayedFrom::Hand),
                player: 0,
                card: site.card.into(),
            }],
        },
        Ev::WouldLeaveHost => crate::LiveEvent::WouldLeave {
            iid: 1,
            by_player: Some(1),
            battle: true,
            kind: LeaveKind::Deleted,
        },
    };
    let mut answers: Vec<Answer> = Vec::new();
    let mut log = String::new();
    for _ in 0..16 {
        let ctx = Ctx::new(
            &g,
            &reg,
            match site.host {
                Host::Battle | Host::CarrierTop => Some(1),
                Host::Hand | Host::Trash => None,
            },
            Some(site.card.to_string()),
            0,
            event.clone(),
            effect.when,
            None,
            None,
            match site.host {
                Host::Hand => Some(0),
                _ => None,
            },
            &answers,
            0,
        );
        let ctx = if matches!(site.host, Host::Trash) {
            ctx.test_from_trash(0)
        } else {
            ctx
        };
        let applied = if site.seeded_reveal {
            crate::AppliedData::from_reports(vec![crate::OpReportData::RevealBatch {
                batch: crate::revealed::RevealBatch::new(0),
                revealed: 4,
                complete: true,
            }])
        } else {
            crate::AppliedData::from_reports(Vec::new())
        };
        match run_every_step(&crate::ActivationCtx::new(ctx), effect, &applied) {
            Ok(done) => {
                log.push_str(&done);
                break;
            }
            Err(NeedDecision(d)) => {
                log.push_str(&serde_json::to_string(&d.kind).unwrap_or_default());
                log.push(' ');
                log.push_str(&serde_json::to_string(&d.prompt.label).unwrap_or_default());
                log.push('\n');
                answers.push(d.kind.selected_answer(stock_answer(&d)));
            }
        }
    }
    log.replace(cand.number, "<CAND>")
        .replace(cand.name, "<CAND>")
}

/// Run the effect and keep going through its `Then` / `Paid` continuations, so a read that lives
/// in step 2 is reached. Payments receive successful component reports. Ordinary continuations
/// receive the SAME `applied` — usually empty, and for
/// a reveal row the same one-report batch — so what step 1 actually did never decides the
/// comparison; only the candidate does.
///
/// Its limit: only the FIRST continuation's reports are the ones step 1 would really have
/// produced. A third step reads the same batch again, where it means something else (BT15-070's
/// add-to-hand reads a reveal report as its own). Both variants read the same wrong thing, so the
/// comparison holds — but a row must not assert anything about a step past the first, and a row
/// whose reading lives that deep needs its own report list rather than this one.
fn run_every_step(
    ctx: &crate::ActivationCtx<'_>,
    effect: &Effect,
    applied: &Applied,
) -> Result<String, NeedDecision> {
    let mut out = String::new();
    let mut outcome = effect.test_run(ctx)?;
    for _ in 0..6 {
        out.push_str(&outcome_line(&outcome));
        out.push('\n');
        outcome = match outcome {
            crate::OutcomeData::ThenSequence { then, .. } => then(ctx, applied)?,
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
fn every_migrated_site_reads_the_text_and_not_the_name() {
    let mut failures: Vec<String> = Vec::new();
    for site in SITES {
        let text_only = transcript(site, candidate(site.text_only_number, "Zzzmon", site.shape));
        let unrelated = transcript(site, candidate(PLAIN, "Zzzmon", site.shape));
        let label = format!("{} {}", site.card, site.site);
        if text_only == unrelated {
            failures.push(format!(
                "{label}: a card with [{}] in its TEXT ({}) changed nothing — this site is still \
                 reading the name, or the row never reaches it",
                site.token, site.text_only_number
            ));
            continue;
        }
        // The name-keyed families cannot have a "name but no text" case (§4-23-1: the name IS
        // text). Where the token is a TRAIT, they can, and a card merely named after one has
        // nothing to offer.
        if site.family == Family::ByTrait {
            let lookalike = transcript(
                site,
                candidate(PLAIN, &format!("{}mon", site.token), site.shape),
            );
            if lookalike != unrelated {
                failures.push(format!(
                    "{label}: [{}] is a TRAIT — a card merely NAMED after it has nothing in its \
                     text, and this site accepted one",
                    site.token
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} migrated site(s) do not read the card's text:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The digivolution line itself, at the entry a player uses: the action list, the line the engine
/// offers, the cost it charges, and the shared answer every other consumer reads.
///
/// EX10-026 prints its Black/Purple Lv.3 line at cost 3 AND 〔進化〕「ナイトモン」の記述がある
/// Lv.3 at cost 2. BT18-058 Kotemon is black and Lv.3, so it satisfies the printed line either
/// way — what the text line adds is the CHEAPER price, and that is what these check.
mod digivolve_entry {
    use super::*;

    fn real(number: &'static str) -> &'static CardDef {
        crate::cards::card(number).unwrap_or_else(|| panic!("{number} is not in the registry"))
    }

    /// A black Lv.3 with [Knightmon] in neither its name nor its text.
    static PLAIN3: CardDef = CardDef {
        number: "T481-PLAIN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// The same, a level up, for the EX10-031 line.
    static PLAIN4: CardDef = CardDef {
        number: "T481-PLAIN4",
        name: "Plainermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn board(source: &str, into: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![source.to_string()]));
        g.players[0].hand = vec![into.into()];
        g.players[0].deck = vec![source.into(); 6];
        g.players[1].deck = vec![source.into(); 6];
        g
    }

    /// Decline everything the new top asks until the turn is idle again.
    fn settle(e: &mut Engine<'_>) {
        for _ in 0..12 {
            let Some(d) = e.decision() else { return };
            // Decline what is optional; answer what is forced with the minimum a legal answer
            // needs, so a mandatory pick cannot loop the engine forever.
            let answer = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                _ => super::stock_answer(d),
            };
            if e.answer_choice(answer) == StepResult::Idle {
                return;
            }
        }
        panic!("the digivolve never settled");
    }

    /// The line labels the engine offers for this digivolve, in its own order.
    fn offered(e: &mut Engine<'_>) -> Vec<String> {
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "two differently-priced lines accept, so the player is asked which"
        );
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseMode { labels, .. }) => {
                labels.iter().map(|l| l.en.to_string()).collect()
            }
            other => panic!("expected a line choice, got {other:?}"),
        }
    }

    fn check(
        into: &'static str,
        member: &'static str,
        plain: &'static CardDef,
        cost: i32,
        token: &str,
    ) {
        let into_def = real(into);
        let reg = Registry::new(vec![into_def, real(member), plain]);
        // ── the family member: the text line is offered, named, and priced ──────────────────
        let g = board(member, into);
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            "{member} → {into} is not even a legal action"
        );
        let mut costs = crate::sim::accepting_printed_line_costs(
            crate::Board::full(&g, g.turn),
            &reg,
            1,
            into_def,
        );
        costs.sort_unstable();
        assert_eq!(
            costs,
            {
                let mut want = vec![printed_cost(into), cost];
                want.sort_unstable();
                want
            },
            "the printed colour line and the text line both accept {member}"
        );
        let mut e = Engine::new(g, &reg);
        let labels = offered(&mut e);
        let text_line = labels
            .iter()
            .position(|l| l.contains(&format!("[{token}] in text")))
            .unwrap_or_else(|| panic!("no in-text line among {labels:?}"));
        assert!(
            labels[text_line].ends_with(&format!("→ Cost {cost}")),
            "the in-text line is the cheap one: {labels:?}"
        );
        e.answer_choice(Answer::Number(text_line as i32));
        // The new top's own [When Digivolving] box asks next; declining costs nothing, and this
        // test is about the LINE, not that box.
        settle(&mut e);
        let c = e.committed();
        assert_eq!(c.memory, 10 - cost, "the text line's cost was paid");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some(into)
        );
        // ── a Lv.N that is neither named nor described: only the printed line ───────────────
        let g = board(plain.number, into);
        assert_eq!(
            crate::sim::accepting_printed_line_costs(
                crate::Board::full(&g, g.turn),
                &reg,
                1,
                into_def
            ),
            vec![printed_cost(into)],
            "only the printed colour line accepts a card with the token nowhere"
        );
        assert!(
            crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 1, into),
            "the printed line still accepts it — the effect-driven path and the post-Would \
             re-check read the same list this assertion just read"
        );
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        settle(&mut e);
        assert_eq!(e.committed().memory, 10 - printed_cost(into));
    }

    /// The printed colour line's cost, read off the card rather than written down twice.
    fn printed_cost(into: &'static str) -> i32 {
        real(into)
            .digivolve
            .iter()
            .filter(|r| r.in_text.is_none())
            .map(|r| r.cost)
            .min()
            .unwrap_or_default()
    }

    #[test]
    fn the_knightmon_text_line_carries_bt18_058_kotemon() {
        check("EX10-026", "BT18-058", &PLAIN3, 2, "Knightmon");
    }

    #[test]
    fn the_knightmon_text_line_carries_bt18_062_gladimon() {
        check("EX10-031", "BT18-062", &PLAIN4, 3, "Knightmon");
    }

    #[test]
    fn the_knightmon_text_line_of_ex10_027_carries_bt18_058_kotemon() {
        check("EX10-027", "BT18-058", &PLAIN3, 2, "Knightmon");
    }

    /// One row per token the 「X」の記述がある digivolve lines use, through the shared line reader
    /// the entry itself calls: a source that has the token only in its TEXT is accepted, a source
    /// with nothing is refused, and — for the lines whose other half is a trait — a source that
    /// carries the trait but prints nothing is refused BY THE TEXT LINE (it is the trait line's).
    #[test]
    fn every_in_text_digivolve_token_accepts_a_text_only_source() {
        // (card, token, level, a real member of that token's text family)
        let rows: [(&str, TextToken, u8, &str); 7] = [
            ("AD1-001", TextToken::Omnimon, 3, "BT5-001"),
            ("BT17-070", TextToken::DarkMasters, 5, "BT15-027"),
            ("EX12-030", TextToken::Jellymon, 4, "BT9-086"),
            ("EX12-048", TextToken::Gokuumon, 5, "EX6-024"),
            ("EX12-051", TextToken::Angoramon, 4, "BT10-091"),
            ("BT21-054", TextToken::ThreeMusketeers, 2, "BT6-060"),
            ("BT25-078", TextToken::ThreeMusketeers, 2, "BT6-060"),
        ];
        for (into, token, level, member) in rows {
            let line = real(into)
                .digivolve
                .iter()
                .find(|r| r.in_text == Some(token))
                .unwrap_or_else(|| panic!("{into} has no in_text slot for {token:?}"));
            assert_eq!(line.level, Some(level), "{into}: the slot's level");
            let fixture = |number: &'static str, level: u8| CardDef {
                number,
                name: "Zzzmon",
                card_type: CardType::Digimon,
                colors: &[Color::Black],
                level: CardNumber::new(level),
                dp: CardNumber::new(3000),
                play_cost: CardNumber::new(3),
                ..CardDef::EMPTY
            };
            let text_only = fixture(member, level);
            assert!(
                crate::card_text::has_in_text(token, &text_only),
                "{member} really is in the {token:?} text family"
            );
            assert!(
                crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&text_only)),
                "{into}: a Lv.{level} source with [{token:?}] only in its text is accepted"
            );
            let nothing = fixture("T481-NONE", level);
            assert!(
                !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&nothing)),
                "{into}: a source with the token nowhere is refused"
            );
            let wrong_level = fixture(member, level + 1);
            assert!(
                !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&wrong_level)),
                "{into}: the slot's own level bound still binds"
            );
        }
    }

    /// The 三銃士 lines used to be modelled as the TRAIT. A card carrying the trait prints the
    /// token, so it still qualifies (Q6379) — but the reverse is the point: a card that prints the
    /// token only in its effect text, with no such trait, is accepted by the text line and would
    /// have been refused by a trait slot.
    #[test]
    fn the_three_musketeers_text_line_takes_a_card_that_only_prints_the_token() {
        let line = real("BT21-071")
            .digivolve
            .iter()
            .find(|r| r.in_text == Some(TextToken::ThreeMusketeers))
            .expect("BT21-071's text line");
        static TEXT_ONLY: CardDef = CardDef {
            number: "BT6-060",
            name: "Zzzmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static TRAIT_ONLY: CardDef = CardDef {
            number: "T481-3MTRAIT",
            name: "Traitmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        assert!(
            !crate::TraitRef::test_exact("三銃士").matches(&LiveCard::loose(&TEXT_ONLY)),
            "the fixture carries no such trait"
        );
        assert!(crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&TEXT_ONLY)
        ));
        // §2-3-4 / Q6379: the trait cell is printed text, so a trait carrier qualifies too.
        assert!(crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&TRAIT_ONLY)
        ));
    }

    /// A line that stayed 名称に「X」を含む must not drift into the text question. BT15-039's face
    /// prints 〔進化〕名称に「ガンマモン」を含むLv.4 — a Lv.4 whose printed TEXT references
    /// [Gammamon] but whose NAME does not is exactly what it must refuse, and what the old
    /// name-slot convention used to let through.
    #[test]
    fn a_name_line_refuses_a_source_that_only_has_the_name_in_its_text() {
        let into = real("BT15-039");
        let line = into
            .digivolve
            .iter()
            .find(|r| r.name == Some("ガンマモン"))
            .expect("BT15-039 keeps its 名称に…を含む line");
        // In the [Gammamon] TEXT family by number (EX12-014 Canoweissmon), named for nothing.
        static TEXT_ONLY: CardDef = CardDef {
            number: "EX12-014",
            name: "Zzzmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static NAMED: CardDef = CardDef {
            number: "T481-GAMMA",
            name: "Blackガンマモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            crate::card_text::has_gammamon_in_text(&TEXT_ONLY),
            "the fixture really is in the text family"
        );
        assert!(
            !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&TEXT_ONLY)),
            "「名称に「ガンマモン」を含む」 asks about the NAME, and this card's name holds nothing"
        );
        assert!(crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&NAMED)
        ));
    }
}

/// The `[Link Condition]`, at the entry a player uses. EX11-027 prints
/// 〈リンク〉「マキナモン」の記述がある and BT25-101 prints the bare 〈リンク〉「ウルカヌスモン」 —
/// the same two readings the digivolution lines draw apart, on the other printed line.
mod link_entry {
    use super::*;

    fn real(number: &'static str) -> &'static CardDef {
        crate::cards::card(number).unwrap_or_else(|| panic!("{number} is not in the registry"))
    }

    /// A host shape: whatever the row needs on top, and a plain Lv.4 body under it.
    fn host(number: &'static str, name: &'static str) -> &'static CardDef {
        Box::leak(Box::new(CardDef {
            number: Box::leak(number.to_string().into_boxed_str()),
            name: Box::leak(name.to_string().into_boxed_str()),
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        }))
    }

    /// The board: the link card in hand at index 0, one host at iid 1.
    fn board(link_card: &str, stack: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(Instance::new(
            1,
            stack.iter().map(|c| c.to_string()).collect(),
        ));
        g.players[0].hand = vec![link_card.into()];
        g.players[0].deck = vec![link_card.into(); 4];
        g.players[1].deck = vec![link_card.into(); 4];
        g
    }

    fn can_link(reg: &Registry, g: &Game) -> bool {
        crate::legal_actions(g, reg)
            .expect("board query settles")
            .contains(&Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            })
    }

    /// Q5846: the host has [Maquinamon] in its text — which its TOP card's print decides
    /// (§4-23-2), so a host carrying it only on a buried digivolution card is refused.
    #[test]
    fn the_maquinamon_link_condition_reads_the_hosts_text() {
        let card = real("EX11-027");
        // EX11-029 Turbomon: [Maquinamon] in its text, not in its name.
        let text_top = host("EX11-029", "Turbomon");
        let plain = host("T481-PLAIN", "Plainmon");
        let reg = Registry::new(vec![card, text_top, plain]);

        let g = board("EX11-027", &["EX11-029"]);
        assert!(
            can_link(&reg, &g),
            "the host's top has [Maquinamon] in its text"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.links.len()),
            Some(1),
            "the link happened"
        );
        assert_eq!(c.memory, 10 - 2, "the printed link cost was paid");

        // §4-23-2: the same card BURIED is that card's text, not the host's.
        assert!(
            !can_link(&reg, &board("EX11-027", &["EX11-029", "T481-PLAIN"])),
            "the [Maquinamon] text is on a digivolution card, so the host does not have it"
        );
        assert!(
            !can_link(&reg, &board("EX11-027", &["T481-PLAIN"])),
            "and a host with no [Maquinamon] anywhere is refused"
        );
    }

    /// §2-3-1-2: BT25-101's condition is a BARE 「ウルカヌスモン」, so it is the card NAMED that —
    /// a lookalike holding the name is not it, and neither is a card that merely mentions it.
    #[test]
    fn the_vulcanusmon_link_condition_is_an_exact_name() {
        let card = real("BT25-101");
        let exact = host("T481-VULC", "ウルカヌスモン");
        let lookalike = host("T481-EXVULC", "エクスウルカヌスモン");
        let reg = Registry::new(vec![card, exact, lookalike]);
        assert!(
            can_link(&reg, &board("BT25-101", &["T481-VULC"])),
            "the host IS [Vulcanusmon]"
        );
        assert!(
            !can_link(&reg, &board("BT25-101", &["T481-EXVULC"])),
            "[ExVulcanusmon] holds the name but is not it"
        );
    }
}

/// The ruling on what "has ≪セーブ≫ in its text" means, at the entries a player uses. A card has it
/// when its OWN printed face shows the icon anywhere — a requirement line and a condition sentence
/// both count, and §4-23-3 does not ask the effect to be usable. The flag is TEXT only: it never
/// hands a card the ＜Save＞ ability.
mod save_flag_rows {
    use super::*;

    fn real(number: &'static str) -> &'static CardDef {
        crate::cards::card(number).unwrap_or_else(|| panic!("{number} is not in the registry"))
    }

    /// Row 1 — the icon printed on the card's OWN requirement line. BT12-061 is a BLACK Lv.4 whose
    /// only ≪セーブ≫ is 「〔進化〕≪セーブ≫の記述があるLv.3から2」, so BT12-041's yellow Lv.4 line
    /// refuses it and only the 「Lv.4 w/＜Save＞ text」 line can take it.
    #[test]
    fn a_requirement_line_alone_makes_the_card_a_save_text_source() {
        let into = real("BT12-041");
        let source = real("BT12-061");
        assert!(
            crate::card_def::prints_save(source),
            "BT12-061's own requirement line prints the icon"
        );
        assert!(
            !source.colors.contains(&Color::Yellow),
            "the printed yellow line cannot be what accepts it"
        );
        let reg = Registry::new(vec![into, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![source.number.to_string()]));
        g.players[0].hand = vec![into.number.into()];
        g.players[0].deck = vec![source.number.into(); 6];
        g.players[1].deck = vec![source.number.into(); 6];
        assert_eq!(
            crate::sim::accepting_printed_line_costs(crate::Board::full(&g, g.turn), &reg, 1, into),
            vec![3],
            "only the ＜Save＞-text line accepts a black Lv.4"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let Some(d) = e.decision() else { break };
            let answer = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                _ => super::stock_answer(d),
            };
            r = e.answer_choice(answer);
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT12-041"),
            "the digivolution completed on the ＜Save＞-text line"
        );
        assert_eq!(c.memory, 10 - 3, "at that line's cost");
    }

    /// Row 2 / the flag is TEXT only. BT12-087 is a TAMER whose only ≪セーブ≫ is a condition
    /// sentence, so it now HAS the text — and §7-2-1's 「≪セーブ≫の記述があるデジモンカード1枚」
    /// still means a DIGIMON card, so it is not a DigiXros material.
    #[test]
    fn a_tamer_with_the_text_is_not_a_digimon_card_material() {
        let xros = real("EX10-015");
        let tamer = real("BT12-087");
        let digimon = real("BT12-014");
        assert!(crate::card_def::prints_save(tamer) && crate::card_def::prints_save(digimon));
        let spec = xros
            .digixros
            .first()
            .and_then(|r| r.materials.first())
            .expect("EX10-015's DigiXros line");
        let live = |number: &str| {
            crate::state::LiveCard::loose(
                crate::cards::card(number).unwrap_or_else(|| panic!("{number}")),
            )
        };
        assert!(
            !spec.matches(&live("BT12-087")),
            "a Tamer is not 「デジモンカード」 however much text it has"
        );
        assert!(
            spec.matches(&live("BT12-014")),
            "a ＜Save＞-text DIGIMON card still fills the slot"
        );
    }
}
