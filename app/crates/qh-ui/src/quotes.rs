//! The dashboard line. A small local bank, not a feed: nothing leaves the
//! machine to fetch a pep talk. Most lines are original; the attributed
//! ones are only quotes we can stand behind. One picks deterministically
//! by day of year, so it reads as a quote of the day.

/// (line, attribution)
const LINES: &[(&str, &str)] = &[
    ("The dose makes the poison.", "Paracelsus"),
    ("Eat food. Not too much. Mostly plants.", "Michael Pollan"),
    ("Walking is man's best medicine.", "attributed to Hippocrates"),
    ("Take care of your body. It's the only place you have to live.", "Jim Rohn"),
    ("A journey of a thousand miles begins with a single step.", "Lao Tzu"),
    ("We are what we repeatedly do. Excellence, then, is not an act, but a habit.", "Will Durant"),
    ("The groundwork of all happiness is health.", "Leigh Hunt"),
    ("Small steps, logged honestly, beat big plans that never start.", ""),
    ("The scale is one number. The trend is the story.", ""),
    ("Protein first, water always, fiber wherever you can get it.", ""),
    ("You do not have to be perfect. You have to be consistent.", ""),
    ("Log the bad days too. The data is not judging you.", ""),
    ("Weight comes off in the kitchen. Fitness is built on your feet.", ""),
    ("A week of honest logging teaches more than a month of guessing.", ""),
    ("Slower is fine. Stopped is the only failure.", ""),
    ("Hunger is a signal, not a command.", ""),
    ("Medication quiets the noise. Habits do the work.", ""),
    ("Eat slowly. The stomach mails the memo twenty minutes late.", ""),
    ("Muscle is the retirement account you fund with protein and effort.", ""),
    ("One good day does not fix a month. One bad day does not erase it either.", ""),
    ("Track it or it did not happen. Memory lies kindly.", ""),
    ("The best diet is the one you can keep doing in March.", ""),
    ("Progress is a trend line, not a single weigh-in.", ""),
    ("Water first. Coffee is a treat, not hydration.", ""),
    ("You are building a habit, not running a sprint.", ""),
    ("Nothing tastes as good as a resting heart rate that keeps dropping.", ""),
    ("If it is logged, it counts. If it counts, it teaches.", ""),
    ("Side effects are data too. Note them and move on.", ""),
    ("Breakfast does not need to be exciting. It needs to be repeatable.", ""),
    ("The pan you wash tonight is the meal prep of tomorrow.", ""),
    ("Tight curves beat dramatic cliffs. Aim for boring and steady.", ""),
    ("Glucose, pressure, pulse. Three numbers that thank you later.", ""),
    ("Your future self is counting on this week's grocery list.", ""),
    ("Rest is part of training. Sleep is part of treatment.", ""),
    ("Portion is a decision, not a sentence.", ""),
    ("Check the trend before you check your mood.", ""),
    ("Nobody logs their way backward. Data only moves forward.", ""),
    ("Health is quiet work. That is why we track it quietly.", ""),
    ("Eat for the body you are keeping, not the one you are leaving.", ""),
    // From docs/glp1_quotes.csv, cleaned to the house rules.
    ("Medication is a helpful tool, but my daily habits build the foundation.", ""),
    ("Quiet food noise gives me the space to listen to what my body actually needs.", ""),
    ("Small, nutrient-dense meals fuel my body better than empty calories ever could.", ""),
    ("The scale measures gravity, not my worth or my overall health.", ""),
    ("I am losing weight to gain energy, strength and longevity.", ""),
    ("Strength training protects my muscle while the medication helps shed the fat.", ""),
    ("Hydration and fiber are my best friends on this journey.", ""),
    ("Nourishing my body is an act of self-respect, not punishment.", ""),
    ("Trust the process. Plateaus are the body adjusting to its new normal.", ""),
    ("Focus on how clothes fit and joints feel, not just a weekly number.", ""),
    ("Every bite counts when the appetite is smaller. Choose foods that love you back.", ""),
    ("Motivation gets me started, but simple daily routines keep me going.", ""),
];

/// The line for today, local time. Deterministic: same day, same line.
pub fn today() -> (&'static str, &'static str) {
    use jiff::{tz::TimeZone, Timestamp};
    let date = Timestamp::now().to_zoned_datetime(TimeZone::system()).date();
    let day = date.day_of_year() as usize;
    LINES[day % LINES.len()]
}
