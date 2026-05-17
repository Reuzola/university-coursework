public class FoodDelivery implements Service{
   
   private String foodName;
   private String restaurantName;
   private double mealPrice;
   private int count;
   private String type;

   public FoodDelivery(String foodName, String restaurantName, double mealPrice, int count, String type) {
      this.foodName = foodName;
      this.restaurantName = restaurantName;
      this.mealPrice = mealPrice;
      this.count = count;
      this.type = type;
   }

   // Getters and setters
   public String getFoodName() {
      return foodName;
   }
   public void setFoodName(String foodName) {
      this.foodName = foodName;
   }
   public String getRestaurantName() {
      return restaurantName;
   }
   public void setRestaurantName(String restaurantName) {
      this.restaurantName = restaurantName;
   }
   public double getMealPrice() {
      return mealPrice;
   }
   public void setMealPrice(double mealPrice) {
      this.mealPrice = mealPrice;
   }
   public int getCount() {
      return count;
   }
   public void setCount(int count) {
      this.count = count;
   }
   public String getType() {
      return type;
   }
   public void setType(String type) {
      this.type = type;
   }
   
   @Override
   public String getServiceType(){
      return type;
   }

   @Override
   public double calculateShippingFee(){
      return 5;
   }

   @Override
   public double calculateService(){
      return (mealPrice * count) + calculateShippingFee();
   }

   @Override
   public String displayServiceInfo(){
      return ("Food Name: " + foodName + "\n" +
      "Restaurant Name: " + restaurantName + "\n" +
      "Meal Price: $" + mealPrice + "\n" +
      "Food Count: " + count);
   }
}
