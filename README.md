# Split2

Given *comma-separated input* perform transformation of input and produce new *presentation*.
Shows how str, data-slices, String and Iterators are working together.

The code is implementation & verification of [Iterator](https://doc.rust-lang.org/std/iter/index.html#implementing-iterator) that performs slicing comma-separated input.

For create a new presentation the [fold](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold) is used.

The pipeline is as follows: 
[Split input] -> [Collect into a vector] -> [Perform transformation]
