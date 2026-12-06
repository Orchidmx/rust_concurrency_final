# STEP 0 "Perplexity"
In the class when the prof first asked us what got us confused he used the word perplexity, I still associate that with "uniqueness" but I was just wrong since it just means that what is confusing to you, what clicks and what doesn't. 

Most of our class assignments were via Word docs so going to documentation through Git was good i guess. 

I first setup my environment on VScode from my cloned repo of the final, and ran each of the tests and some failed 
 

Below im going to attach my terminal output

## failures:
            engine::tests::bad_policy
            engine::tests::budget_wait
            engine::tests::gap
            engine::tests::wake
            tests::cpu_budget_limits_expensive_tasks
            tests::producer_follows_a_scheduled_arrival_time
            tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

test result: FAILED. 10 passed; 7 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.00s


I started with the READme file, things were kinda weird at first but I read the whole thing and took notes on my Ipad which i think I might add to the repo as well. My first point of confusion came from is the job a resource?? would worker in this case be consired a thread. The junior dev approach is FIFO? Bro what about important jobs? Okay yes workers are the threads. Is each successful getting of a job adding one to the budget???


Jobs per run	1,000
Job kinds	Io (about 70%, cost 10) and Cpu (about 30%, cost 35)
Durations	Random, exponential, mean 200 ms, at least 1 ms
Arrivals	Random gaps, exponential, mean 20 ms; the first job is due at time zero
Workers	8
Budget	100 units

2 different jobs have different weights as there is a model cost, a job USES resources each job needs only one of the workers.


## STEP 1
What is the data? what is the problem asking you to fix or better??? what are some limitations, What are the constraints?
There is failure of tests happening from the junior dev's approach, my task is to fix the failing tests that I got from initially running and it seems to be that the other dev complaints seem to be true. 
If i run a test compare ur `Solution` against the clients `Baseline` on the same jobs:

```sh
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
```
Im witing for every job (took a long time) aseline records: runs/1796526654608-26604 | Solution records: runs/1796526857560-26604
Same 1000 jobs | baseline 202.943 s | solution 202.949 s | time saved -0.00%
test tests::compare_solution_with_baseline ... ok       

so this is the base level, basically each job lasts like 200ms and there is a total of 1000. Basically the junior dev and the client's approach take about the ame time. I would assume my constraints to be basically a compilable approach as well asguaranteeing concurrency, one worker must not do all 1000 jobs.


These are some of my reference notes
"https://notability.com/app/note/10c695eb-6e27-4c2a-8716-78cd33d3ad4f?utm_medium=note_share&utm_source=Copy%20Link&utm_content=iOS"
I think an account is required though

## STEP 2 BRAINSTORM
well in this case i think there needs to be a level of priority to each job some might be more important and need to be in a priority list but how do we figure out which job is more important than the other????
 Each job has a cost, a duration and a waiting period im gonna think back to my OS class and think of scheduling techniques one in use is already FIFO, but I recall also covering Priority SCheduling,  but I think we need a mix of scheduling techniques,i might be wrong but if we can somehow apply a policy that we state that certain CPU jobs need to fit first until the buidget is 70 percent full then apply IO jobs after? Would that be optimal? Im stuck here and I want to go ahead and apply this logic so I'm going to ask AI if this is a reasonable approach and let it "judge me": 


